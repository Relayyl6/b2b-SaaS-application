#![allow(unused)]
use analytics::*;

use actix_web::{middleware as actix_middleware, web, App, HttpResponse, HttpServer};
use analytics::cache::CacheService;
use analytics::publisher::RabbitPublisher;
use analytics::recommendations::RecommendationService;
use analytics::worker::consumer::RabbitConsumer;
use dotenvy::dotenv;
use handlers::{AIService, AnalyticsRepo};
use platform::db_router::DynamicPoolRouter;
use platform::middleware::rate_limiter::RateLimiter;
use platform::middleware::request_id::RequestId;
use platform::middleware::tenant_middleware::{load_jwks_from_env, TenantAuthMiddleware};
use platform::streams::StreamPublisher;
use redis::Client as RedisClient;
use sqlx::postgres::PgPoolOptions;
use sqlx::Executor;
use std::env;
use std::sync::Arc;
use std::time::Duration;
use tokio::signal;
use tokio::sync::RwLock;
use tokio_util::sync::CancellationToken;
use tracing::{error, info, instrument, warn};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

// ============================================================================
// Service Health Status
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceHealth {
    Healthy,
    Degraded,
    Unhealthy,
}

#[derive(Debug, Clone)]
pub struct ServiceStatus {
    pub database: ServiceHealth,
    pub redis: ServiceHealth,
    pub rabbit: ServiceHealth,
    pub ml_service: ServiceHealth,
}

impl ServiceStatus {
    pub fn is_critical_ok(&self) -> bool {
        self.database == ServiceHealth::Healthy
    }

    pub fn summary(&self) -> String {
        format!(
            "DB: {:?}, Redis: {:?}, Rabbit: {:?}, ML: {:?}",
            self.database, self.redis, self.rabbit, self.ml_service
        )
    }
}

// ============================================================================
// OpenAPI Configuration (Synced ONLY to Wired Handlers)
// ============================================================================

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::get_analytics,
        handlers::post_analytics,
        handlers::ai_support_triage,
        handlers::get_triage_analytics,
        crate::handlers::lead_scoring::score_lead,
        handlers::rfq_handlers::create_rfq,
        handlers::rfq_handlers::list_rfqs,
        handlers::rfq_handlers::get_rfq,
        handlers::rfq_handlers::update_rfq,
        handlers::rfq_handlers::submit_rfq,
        handlers::rfq_handlers::approve_rfq,
        handlers::rfq_handlers::reject_rfq,
        handlers::rfq_handlers::cancel_rfq,
        handlers::rfq_handlers::get_audit_log,
        handlers::procurement_handlers::ai_generate_pos,
        recommendations::get_personalized_feed,
        recommendations::get_trending_recommendations,
        recommendations::get_similar_products
    ),
    components(schemas(
        crate::models::AnalyticsEvent,
        crate::models::Event,
        crate::models::AnalyticsRequestQuery,
        crate::models::AnalyticsRequestBody,
        crate::handlers::AiSupportTriageRequest,
        crate::handlers::AiSupportTriageResponse,
        handlers::missing_models::AttachmentInfo,
        handlers::missing_models::TriageCustomerHistory,
        handlers::missing_models::SatisfactionScore,
        handlers::missing_models::TriageSentimentAnalysis,
        handlers::missing_models::SentimentType,
        handlers::missing_models::SatisfactionLevel,
        handlers::missing_models::TicketCategory,
        handlers::missing_models::TriageAnalyticsResponse,
        crate::handlers::lead_scoring::ScoreLeadRequest,
        crate::handlers::lead_scoring::ScoreLeadResponse,
        crate::handlers::lead_scoring::ScoringFactors,
        handlers::missing_models::CreateRfqRequest,
        handlers::missing_models::CreateRfqLineItemRequest,
        handlers::missing_models::UpdateRfqRequest,
        handlers::missing_models::SubmitReasonRequest,
        handlers::missing_models::RfqListQuery,
        handlers::missing_models::CreateQuoteRequest,
        handlers::missing_models::CreateQuoteItemRequest,
        handlers::missing_models::RfqRequest,
        handlers::missing_models::RfqLineItem,
        handlers::missing_models::RfqQuote,
        handlers::missing_models::RfqQuoteItem,
        handlers::missing_models::RfqAuditLog,
        handlers::missing_models::GeneratePosRequest,
        handlers::missing_models::GeneratePosResponse,
        recommendations::RecommendationAlgorithm,
        recommendations::RecommendationReason,
        recommendations::RecommendationQuery,
        recommendations::PaginationInfo,
        recommendations::RecommendationMetadata,
        recommendations::RecommendationsResponse
    ))
)]
struct ApiDoc;

// ============================================================================
// Application State
// ============================================================================

#[derive(Clone)]
pub struct AppState {
    pub pool: Arc<sqlx::PgPool>,
    pub db_router: Arc<DynamicPoolRouter>,
    pub redis_client: Arc<RedisClient>,
    pub ai_service: Arc<AIService>,
    pub recommendation_service: Arc<RecommendationService>,
    pub analytics_repo: Arc<AnalyticsRepo>,
    pub cache_service: Arc<CacheService>,
    pub status: Arc<RwLock<ServiceStatus>>,
}

impl AppState {
    /// Non-panicking deep readiness check for PostgreSQL and Redis.
    pub async fn health_check(&self) -> ServiceStatus {
        let mut status = self.status.read().await.clone();

        // Check database via lightweight query
        status.database = match sqlx::query_scalar::<_, i32>("SELECT 1")
            .fetch_one(self.pool.as_ref())
            .await
        {
            Ok(_) => ServiceHealth::Healthy,
            Err(e) => {
                error!(error = %e, "Database health check failed");
                ServiceHealth::Unhealthy
            }
        };

        // Check Redis without `.unwrap()` panic on connection outage
        status.redis = match self.redis_client.get_multiplexed_async_connection().await {
            Ok(mut conn) => match redis::cmd("PING").query_async::<_, String>(&mut conn).await {
                Ok(_) => ServiceHealth::Healthy,
                Err(e) => {
                    warn!(error = %e, "Redis PING failed during health check");
                    ServiceHealth::Degraded
                }
            },
            Err(e) => {
                warn!(error = %e, "Redis connection failed during health check");
                ServiceHealth::Degraded
            }
        };

        *self.status.write().await = status.clone();
        status
    }
}

// ============================================================================
// Configuration Validation
// ============================================================================

#[derive(Debug, Clone)]
pub struct Config {
    pub service_port: u16,
    pub database_url: String,
    pub redis_url: String,
    pub ml_endpoint: String,
    pub cv_endpoint: String,
    pub recommendation_model_endpoint: String,
    pub notification_endpoint: String,
    pub amqp_url: Option<String>,
    pub log_level: String,
    pub run_migrations: bool,
    pub enable_swagger: bool,
    pub workers: usize,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        dotenv().ok();
        let is_prod = env::var("ENVIRONMENT").as_deref() == Ok("production");

        let service_port = env::var("SERVICE_PORT")
            .unwrap_or_else(|_| platform::contracts::service_ports::ANALYTICS_PORT.to_string())
            .parse::<u16>()
            .map_err(|e| format!("Invalid SERVICE_PORT: {}", e))?;

        let database_url = env::var("DATABASE_URL").map_err(|_| "DATABASE_URL not set")?;
        if database_url.trim().is_empty() {
            return Err("DATABASE_URL cannot be empty".to_string());
        }
        if service_port == 0 {
            return Err("Invalid service port: 0".to_string());
        }

        let redis_url = env::var("REDIS_URL").or_else(|_| {
            if is_prod {
                Err("REDIS_URL must be explicitly configured in production".to_string())
            } else {
                Ok("redis://127.0.0.1:6379".to_string())
            }
        })?;

        let ml_endpoint = env::var("ML_SERVICE_URL")
            .or_else(|_| env::var("ML_ENDPOINT"))
            .unwrap_or_else(|_| "http://127.0.0.1:8000".to_string());

        let cv_endpoint = env::var("CV_SERVICE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8001".to_string());

        let recommendation_model_endpoint = env::var("ML_MODEL_ENDPOINT")
            .unwrap_or_else(|_| ml_endpoint.clone());

        let notification_endpoint = env::var("NOTIFICATIONS_SERVICE_URL")
            .or_else(|_| env::var("NOTIFICATION_ENDPOINT"))
            .unwrap_or_else(|_| {
                platform::contracts::service_ports::resolve_service_url(
                    "NOTIFICATIONS_SERVICE_URL",
                    platform::contracts::service_ports::NOTIFICATIONS_PORT,
                )
            });

        let amqp_url = env::var("AMQP_URL")
            .or_else(|_| env::var("AMQP_ADDR"))
            .ok()
            .filter(|s| !s.trim().is_empty());

        let log_level = env::var("RUST_LOG").unwrap_or_else(|_| "info".to_string());

        // Default: run migrations automatically in dev, require explicit RUN_MIGRATIONS=true in prod
        let run_migrations = match env::var("RUN_MIGRATIONS") {
            Ok(v) => v == "true" || v == "1",
            Err(_) => !is_prod,
        };

        let enable_swagger = env::var("ENABLE_SWAGGER")
            .map(|v| v == "true" || v == "1")
            .unwrap_or(false);

        let workers = env::var("HTTP_WORKERS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .filter(|&n| n >= 1 && n <= 64)
            .unwrap_or(4);

        Ok(Config {
            service_port,
            database_url,
            redis_url,
            ml_endpoint,
            cv_endpoint,
            recommendation_model_endpoint,
            notification_endpoint,
            amqp_url,
            log_level,
            run_migrations,
            enable_swagger,
            workers,
        })
    }
}

// ============================================================================
// Service Initialization
// ============================================================================

#[instrument(skip_all)]
async fn initialize_services(config: &Config) -> Result<AppState, Box<dyn std::error::Error>> {
    info!("Initializing core services...");

    // 1. Database Pool with per-connection statement_timeout guard (AUD-17)
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .acquire_timeout(Duration::from_secs(10))
        .after_connect(|conn, _meta| {
            Box::pin(async move {
                conn.execute("SET statement_timeout = '15s'").await?;
                Ok(())
            })
        })
        .connect(&config.database_url)
        .await?;

    if config.run_migrations {
        info!("Running database migrations (RUN_MIGRATIONS=true)...");
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.set_ignore_missing(true);
        migrator.run(&pool).await?;
    } else {
        info!("Skipping in-process migrations (RUN_MIGRATIONS=false)");
    }

    let db_router = DynamicPoolRouter::new(pool.clone());

    // 2. Redis Client
    let redis_client = RedisClient::open(config.redis_url.as_str())?;
    {
        let mut conn = redis_client.get_multiplexed_async_connection().await?;
        let _: String = redis::cmd("PING").query_async(&mut conn).await?;
    }
    info!("Database and Redis initialized");

    let analytics_repo = AnalyticsRepo::new(&pool);
    let ai_service = AIService::new(config.ml_endpoint.clone(), config.cv_endpoint.clone());
    let recommendation_service =
        RecommendationService::new(pool.clone(), config.recommendation_model_endpoint.clone());
    let cache_service = CacheService::new();

    let status = ServiceStatus {
        database: ServiceHealth::Healthy,
        redis: ServiceHealth::Healthy,
        rabbit: ServiceHealth::Degraded,
        ml_service: ServiceHealth::Healthy,
    };

    Ok(AppState {
        pool: Arc::new(pool),
        db_router: Arc::new(db_router),
        redis_client: Arc::new(redis_client),
        ai_service: Arc::new(ai_service),
        recommendation_service: Arc::new(recommendation_service),
        analytics_repo: Arc::new(analytics_repo),
        cache_service: Arc::new(cache_service),
        status: Arc::new(RwLock::new(status)),
    })
}

// ============================================================================
// Background Workers (Cancellation-Aware + Central Outbox Sync)
// ============================================================================

#[instrument(skip_all)]
async fn spawn_workers(app_state: &AppState, config: &Config, shutdown_token: CancellationToken) {
    info!("Starting background workers...");

    // Worker 0: Transactional Outbox -> Central Event Store & Redis Streams (CRITICAL)
    match StreamPublisher::new(&config.redis_url) {
        Ok(stream_publisher) => {
            platform::streams::start_outbox_worker(app_state.pool.as_ref().clone(), stream_publisher);
            info!("Transactional outbox worker started (syncing to domain streams + stream:central_events)");
        }
        Err(e) => {
            error!(error = %e, "Failed to initialize StreamPublisher for outbox worker");
        }
    }

    // Worker 1: RabbitMQ Consumer (Inbound Firehose -> analytics.events)
    {
        let consumer = RabbitConsumer::new(app_state.pool.as_ref());
        let pool = app_state.pool.clone();
        let redis = app_state.redis_client.clone();
        let status = app_state.status.clone();
        let cancel = shutdown_token.clone();

        tokio::spawn(async move {
            info!("RabbitConsumer starting...");
            let redis_data = web::Data::from(redis.clone());
            loop {
                tokio::select! {
                    _ = cancel.cancelled() => {
                        info!("RabbitConsumer shutting down cleanly");
                        break;
                    }
                    res = consumer.run(pool.as_ref(), &redis_data) => {
                        match res {
                            Ok(_) => break,
                            Err(e) => {
                                error!(error = %e, "RabbitConsumer error, restarting in 10s");
                                status.write().await.rabbit = ServiceHealth::Unhealthy;
                                tokio::select! {
                                    _ = cancel.cancelled() => break,
                                    _ = tokio::time::sleep(Duration::from_secs(10)) => {}
                                }
                            }
                        }
                    }
                }
            }
        });
    }

    // Worker 2: Redis Streams Consumer (All Platform + Analytics Events -> analytics.events)
    {
        let pool = app_state.pool.clone();
        let redis = app_state.redis_client.clone();
        let status = app_state.status.clone();
        let recommendation_service = app_state.recommendation_service.clone();
        let cancel = shutdown_token.clone();

        tokio::spawn(async move {
            info!("RedisConsumer starting...");
            loop {
                tokio::select! {
                    _ = cancel.cancelled() => {
                        info!("RedisConsumer shutting down cleanly");
                        break;
                    }
                    res = analytics::worker::redis_consumer::run_redis_consumer(
                        pool.as_ref().clone(),
                        web::Data::from(redis.clone()),
                        recommendation_service.clone(),
                    ) => {
                        match res {
                            Ok(_) => break,
                            Err(e) => {
                                error!(error = %e, "RedisConsumer error, restarting in 10s");
                                status.write().await.redis = ServiceHealth::Degraded;
                                tokio::select! {
                                    _ = cancel.cancelled() => break,
                                    _ = tokio::time::sleep(Duration::from_secs(10)) => {}
                                }
                            }
                        }
                    }
                }
            }
        });
    }

    // Worker 3: Rabbit Publisher + Inventory Forecaster (Advisory-Locked)
    {
        let status = app_state.status.clone();
        let pool = app_state.pool.clone();
        let amqp_url = config.amqp_url.clone();
        let cancel = shutdown_token.clone();

        if let Some(amqp_url) = config.amqp_url.clone() {
            tokio::spawn(async move {
                match RabbitPublisher::with_url(amqp_url).await {
                    Ok(publisher) => {
                        status.write().await.rabbit = ServiceHealth::Healthy;
                        tokio::select! {
                            _ = cancel.cancelled() => info!("Forecaster shutting down cleanly"),
                            _ = analytics::worker::forecasting::run_forecaster(
                                pool.as_ref().clone(),
                                publisher,
                            ) => {}
                        }
                    }
                    Err(e) => {
                        warn!(error = %e, "Failed to initialize RabbitPublisher; forecaster disabled");
                        status.write().await.rabbit = ServiceHealth::Degraded;
                    }
                }
            });
        } else {
            info!("AMQP_URL/AMQP_ADDR not set — running on Redis Streams only (MVP mode, RabbitMQ disabled)");
        }
    }

    // Worker 4: Health Check Monitor
    {
        let app_state_clone = app_state.clone();
        let cancel = shutdown_token.clone();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = cancel.cancelled() => break,
                    _ = tokio::time::sleep(Duration::from_secs(30)) => {
                        let health = app_state_clone.health_check().await;
                        info!(summary = %health.summary(), "Periodic health check");
                    }
                }
            }
        });
    }

    // Worker 4b: Nightly Lead Scoring Worker (Advisory-Locked)
    {
        let pool_clone = app_state.pool.as_ref().clone();
        let redis_clone = app_state.redis_client.as_ref().clone();
        let cancel = shutdown_token.clone();
        tokio::spawn(async move {
            tokio::select! {
                _ = cancel.cancelled() => info!("Nightly lead scoring worker shutting down"),
                _ = crate::handlers::nightly_lead_scoring_worker(pool_clone, redis_clone) => {}
            }
        });
    }

    // Worker 5: Cron Scheduler (Advisory-Locked Sweepers)
    {
        let pool = app_state.pool.clone();
        let cancel = shutdown_token.clone();
        tokio::spawn(async move {
            use tokio_cron_scheduler::{Job, JobScheduler};

            let mut sched = match JobScheduler::new().await {
                Ok(s) => s,
                Err(e) => {
                    error!(error = %e, "Failed to create job scheduler");
                    return;
                }
            };

            let pool_rfq = pool.clone();
            if let Ok(job) = Job::new_async("0 */5 * * * *", move |_, _| {
                let p = pool_rfq.clone();
                Box::pin(async move {
                    crate::sweepers::rfq_expiry::sweep_expired_rfqs(p.as_ref().clone()).await;
                })
            }) {
                let _ = sched.add(job).await;
            }

            let pool_review = pool.clone();
            if let Ok(job) = Job::new_async("0 */30 * * * *", move |_, _| {
                let p = pool_review.clone();
                Box::pin(async move {
                    crate::sweepers::order_review::sweep_review_prompts(p.as_ref().clone()).await;
                })
            }) {
                let _ = sched.add(job).await;
            }

            let pool_campaign = pool.clone();
            if let Ok(job) = Job::new_async("0 0 * * * *", move |_, _| {
                let p = pool_campaign.clone();
                Box::pin(async move {
                    crate::sweepers::campaign_deactivation::sweep_expired_campaigns(
                        p.as_ref().clone(),
                    )
                    .await;
                })
            }) {
                let _ = sched.add(job).await;
            }

            if let Err(e) = sched.start().await {
                error!(error = %e, "Failed to start cron job scheduler");
                return;
            }

            cancel.cancelled().await;
            info!("Shutting down cron job scheduler...");
            let _ = sched.shutdown().await;
        });
    }

    info!("All background workers spawned");
}

// ============================================================================
// Graceful Shutdown Signal Handling (Real SIGTERM on Unix + Ctrl-C)
// ============================================================================

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sigterm) = signal::unix::signal(signal::unix::SignalKind::terminate()) {
            sigterm.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => info!("Received SIGINT"),
        _ = terminate => info!("Received SIGTERM"),
    }
}

// ============================================================================
// Main Entry Point
// ============================================================================

#[tokio::main]
async fn main() -> std::io::Result<()> {
    if env::var("DUMP_OPENAPI").is_ok() {
        let spec = ApiDoc::openapi().to_pretty_json().unwrap();
        std::fs::write("../sdk/openapi.json", spec)?;
        std::process::exit(0);
    }

    let config = Config::from_env().unwrap_or_else(|e| {
        eprintln!("Configuration error: {}", e);
        std::process::exit(1);
    });

    // Wire OpenTelemetry + structured JSON logging + Prometheus metrics (AUD-23)
    platform::observability::init_observability("analytics");
    platform::metrics::init_metrics("analytics");

    let jwks = load_jwks_from_env().unwrap_or_else(|e| {
        error!(error = %e, "JWKS initialization failed");
        std::process::exit(1);
    });

    info!(port = config.service_port, "Starting Analytics Service (Hardened)");

    let app_state = initialize_services(&config).await.map_err(|e| {
        error!(error = %e, "Service initialization failed");
        std::io::Error::new(std::io::ErrorKind::Other, "Service initialization failed")
    })?;

    let app_state_web = web::Data::new(app_state.clone());

    let triage_svc = crate::handlers::SupportTriageService::new(
        app_state.pool.as_ref().clone(),
        config.ml_endpoint.clone(),
        config.notification_endpoint.clone(),
    );
    if let Err(e) = triage_svc.initialize().await {
        warn!(error = ?e, "Support triage warm-up warning (continuing with lazy per-tenant models)");
    }
    let support_triage_svc = Arc::new(triage_svc);

    let rfq_service = web::Data::new(handlers::rfq_handlers::RfqService::new(
        app_state.pool.as_ref().clone(),
        app_state.redis_client.as_ref().clone(),
    ));

    let shutdown_token = CancellationToken::new();
    spawn_workers(&app_state, &config, shutdown_token.clone()).await;

    let enable_swagger = config.enable_swagger;
    let redis_for_rl = app_state.redis_client.as_ref().clone();

    let server = HttpServer::new(move || {
        let mut app = App::new()
            .wrap(RequestId)
            .wrap(actix_middleware::Logger::default())
            .wrap(
                actix_middleware::DefaultHeaders::new()
                    .add(("X-Content-Type-Options", "nosniff"))
                    .add(("X-Frame-Options", "DENY"))
                    .add(("Referrer-Policy", "strict-origin-when-cross-origin"))
                    .add(("Strict-Transport-Security", "max-age=63072000; includeSubDomains"))
                    .add(("Cache-Control", "no-store")),
            )
            .wrap(actix_middleware::NormalizePath::trim())
            .wrap(actix_middleware::Compress::default())
            .wrap(RateLimiter {
                redis_client: redis_for_rl.clone(),
            })
            .wrap(
                TenantAuthMiddleware::with_redis(app_state_web.redis_client.as_ref().clone())
                    .with_jwks(jwks.clone()),
            )
            .app_data(web::JsonConfig::default().limit(1024 * 1024))
            .app_data(web::PayloadConfig::new(1024 * 1024))
            .app_data(app_state_web.clone())
            .app_data(web::Data::new(app_state_web.pool.as_ref().clone()))
            .app_data(web::Data::new(app_state_web.db_router.as_ref().clone()))
            .app_data(web::Data::new(app_state_web.ai_service.as_ref().clone()))
            .app_data(web::Data::new(
                app_state_web.recommendation_service.as_ref().clone(),
            ))
            .app_data(web::Data::new(app_state_web.analytics_repo.as_ref().clone()))
            .app_data(web::Data::new(app_state_web.cache_service.as_ref().clone()))
            .app_data(web::Data::new(app_state_web.redis_client.as_ref().clone()))
            .app_data(web::Data::from(support_triage_svc.clone()))
            .app_data(rfq_service.clone())
            .configure(routes::configure)
            .configure(reporting::configure)
            .configure(recommendations::configure)
            .configure(health_routes::configure)
            .route("/healthz", web::get().to(liveness_probe))
            .route("/readyz", web::get().to(health_check))
            .route("/health", web::get().to(health_check));

        if enable_swagger {
            app = app.service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi()),
            );
        }

        app
    })
    .bind(format!("0.0.0.0:{}", config.service_port))?
    .shutdown_timeout(30)
    .workers(config.workers)
    .run();

    let server_handle = server.handle();
    let cancel_for_signal = shutdown_token.clone();
    tokio::spawn(async move {
        shutdown_signal().await;
        info!("Initiating graceful shutdown of workers and HTTP server...");
        cancel_for_signal.cancel();
        server_handle.stop(true).await;
    });

    info!(port = config.service_port, "Analytics Service is ready");
    server.await?;
    info!("Analytics Service shut down cleanly");
    Ok(())
}

// ============================================================================
// Health & Readiness Probes
// ============================================================================

/// Fast liveness probe — returns 200 OK as long as the HTTP event loop is responsive.
pub async fn liveness_probe() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "alive",
        "service": "analytics",
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}

/// Deep readiness probe — checks PostgreSQL & Redis without panicking.
#[instrument(skip_all)]
pub async fn health_check(state: web::Data<AppState>) -> HttpResponse {
    let health = state.health_check().await;
    let body = serde_json::json!({
        "status": if health.is_critical_ok() { "healthy" } else { "unhealthy" },
        "services": {
            "database": format!("{:?}", health.database),
            "redis": format!("{:?}", health.redis),
            "rabbit": format!("{:?}", health.rabbit),
            "ml_service": format!("{:?}", health.ml_service),
        },
        "timestamp": chrono::Utc::now().to_rfc3339(),
    });

    if health.is_critical_ok() {
        HttpResponse::Ok().json(body)
    } else {
        HttpResponse::ServiceUnavailable().json(body)
    }
}
