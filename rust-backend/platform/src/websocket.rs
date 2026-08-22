use actix_web::{web, Error, HttpRequest, HttpResponse};
use actix_ws::{Message, Session};
use futures_util::StreamExt;
use std::time::{Duration, Instant};
use tokio::time::interval;
use tracing::{debug, error, warn};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Deserialize)]
struct WsAction {
    action: String,
    channel: String,
}

#[derive(Serialize)]
struct WsResponse {
    status: String,
    message: String,
}

pub async fn ws_handler(
    req: HttpRequest,
    stream: web::Payload,
    redis_client: web::Data<redis::Client>,
) -> Result<HttpResponse, Error> {
    let (response, session, mut msg_stream) = actix_ws::handle(&req, stream)?;
    
    let client_ip = req.connection_info().realip_remote_addr().unwrap_or("unknown").to_string();
    debug!("New WebSocket connection established");

    let mut session_clone = session.clone();
    let redis_client = redis_client.get_ref().clone();

    actix_web::rt::spawn(async move {
        let mut last_heartbeat = Instant::now();
        let mut _interval = interval(HEARTBEAT_INTERVAL);
        
        #[allow(deprecated)]
        let mut pubsub_conn = match redis_client.get_async_connection().await {
            Ok(conn) => conn.into_pubsub(),
            Err(e) => {
                error!("Failed to acquire dedicated Redis connection for WS: {:?}", e);
                let _ = session_clone.close(None).await;
                return;
            }
        };

        let mut session_for_redis = session_clone.clone();
        
        // Channel to dynamically send subscription requests from the client loop to the Redis loop
        let (sub_tx, mut sub_rx) = tokio::sync::mpsc::unbounded_channel::<String>();
        
        actix_web::rt::spawn(async move {
            let mut pubsub_stream = pubsub_conn.on_message();
            
            loop {
                tokio::select! {
                    Some(channel) = sub_rx.recv() => {
                        // Drop the stream to release the mutable borrow on pubsub_conn
                        drop(pubsub_stream);
                        
                        // Execute the dynamic Redis subscribe command
                        if let Err(e) = pubsub_conn.subscribe(&channel).await {
                            error!("Failed to subscribe to Redis channel {}: {}", channel, e);
                        } else {
                            debug!("Successfully subscribed to Redis channel: {}", channel);
                        }
                        
                        // Recreate the stream
                        pubsub_stream = pubsub_conn.on_message();
                    },
                    msg_opt = pubsub_stream.next() => {
                        match msg_opt {
                            Some(msg) => {
                                if let Ok(payload) = msg.get_payload::<String>() {
                                    if let Err(e) = session_for_redis.text(payload).await {
                                        warn!("Failed to stream Redis payload to WS client: {}", e);
                                        break;
                                    }
                                }
                            },
                            None => {
                                warn!("Redis PubSub stream ended unexpectedly");
                                break;
                            }
                        }
                    }
                }
            }
        });

        while let Some(Ok(msg)) = msg_stream.next().await {
            match msg {
                Message::Ping(bytes) => {
                    last_heartbeat = Instant::now();
                    let _ = session_clone.pong(&bytes).await;
                }
                Message::Pong(_) => {
                    last_heartbeat = Instant::now();
                }
                Message::Text(text) => {
                    if let Ok(action) = serde_json::from_str::<WsAction>(&text) {
                        if action.action == "subscribe" {
                            // Forward the channel request to the Redis listener task
                            let _ = sub_tx.send(action.channel.clone());
                            
                            let resp = WsResponse {
                                status: "success".to_string(),
                                message: format!("Subscribed to channel: {}", action.channel),
                            };
                            let _ = session_clone.text(serde_json::to_string(&resp).unwrap_or_default()).await;
                        }
                    } else {
                        warn!("Received malformed action payload from WS client");
                    }
                }
                Message::Binary(bin) => {
                    debug!("Received binary CRDT sync ({} bytes)", bin.len());
                }
                Message::Close(reason) => {
                    debug!("Client closed connection safely. Reason: {:?}", reason);
                    let _ = session_clone.close(reason).await;
                    break;
                }
                Message::Continuation(_) | Message::Nop => {}
            }

            if last_heartbeat.elapsed() > CLIENT_TIMEOUT {
                warn!("Client {} timed out. Reclaiming connection.", client_ip);
                let _ = session_clone.close(None).await;
                break;
            }
        }
    });

    Ok(response)
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/ws", web::get().to(ws_handler));
}
