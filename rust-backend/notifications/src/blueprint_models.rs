// Auto-generated foundational structs from blueprints
// These must be integrated into models.rs manually

use serde::{Serialize, Deserialize};

// --- Blueprint API Payload ---
// POST /api/v1/notifications/route
//   // Request
//   {
//     "event_type": "invoice.generated",
//     "channels": ["email", "sms"],
//     "payload": { "invoice_id": "inv_123" }
//   }
//   // Response
//   {
//     "id": "evt_987",
//     "status": "queued"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.notifications.route({ eventType: "invoice.generated", channels: ["email"] });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/notifications/smart-send
//   // Request
//   {
//     "recipient_id": "usr_456",
//     "template_id": "tpl_001"
//   }
//   // Response
//   {
//     "id": "msg_111",
//     "scheduled_for": "2024-05-10T14:30:00Z"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.notifications.smartSend({ recipientId: "usr_456", templateId: "tpl_001" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/notifications/dispatch
//   // Request
//   {
//     "idempotency_key": "idem_abc123",
//     "message": "Payment failed"
//   }
//   // Response
//   {
//     "id": "msg_222",
//     "status": "processing"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.notifications.dispatch({ idempotencyKey: "idem_abc", message: "Failed" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/websockets/broadcast
//   // Request
//   {
//     "topic": "tenant_123_inventory",
//     "payload": { "sku": "STEEL-01", "qty": 500 }
//   }
//   // Response
//   {
//     "id": "brd_999",
//     "clients_reached": 45
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.websockets.broadcast({ topic: "inventory", payload: { sku: "A" } });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/notifications/limits
//   // Request
//   {}
//   // Response
//   {
//     "limit": 1000,
//     "remaining": 995,
//     "reset_in_seconds": 3600
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.notifications.getLimits();
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/emails/transactional
//   // Request
//   {
//     "to": "admin@b2b.com",
//     "subject": "Password Reset",
//     "priority": "high"
//   }
//   // Response
//   {
//     "id": "eml_555",
//     "status": "sent"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.emails.sendTransactional({ to: "admin@b2b.com", priority: "high" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/templates/render
//   // Request
//   {
//     "template_id": "tpl_liquid_1",
//     "context": { "user_name": "Alice" }
//   }
//   // Response
//   {
//     "html": "<p>Hello Alice</p>"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.templates.render({ templateId: "tpl_1", context: { name: "Alice" } });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/emails/verify
//   // Request
//   { "email": "procurement@dead-domain.com" }
//   // Response
//   { "is_safe": false, "reason": "mx_unreachable" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.emails.verifyReputation({ email: "test@domain.com" });
// --- End Payload ---

// --- Blueprint API Payload ---
// PUT /api/v1/notifications/msg_123/read
//   // Request
//   { "region": "eu-central-1" }
//   // Response
//   { "status": "synced" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.notifications.markRead({ id: "msg_123", region: "eu" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/webhooks/trigger
//   // Request
//   {
//     "endpoint_id": "whk_777",
//     "payload": { "order": "123" }
//   }
//   // Response
//   { "status": "dispatched" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const isValid = client.webhooks.verifySignature(rawBody, signature, secret);
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/push/silent-sync
//   // Request
//   {
//     "device_token": "token_abc",
//     "sync_type": "catalog_update"
//   }
//   // Response
//   { "status": "sent" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.push.sendSilent({ token: "abc", type: "catalog" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/workflows/approve
//   // Request
//   {
//     "workflow_id": "wf_444",
//     "step_id": "step_2",
//     "action": "approve"
//   }
//   // Response
//   { "next_step": "vp_approval", "status": "pending" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.workflows.submitApproval({ workflowId: "wf_1", action: "approve" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/alerts/inventory-restock
//   // Request
//   { "sku": "WIDGET-X", "quantity_added": 5000 }
//   // Response
//   { "batches_scheduled": 50 }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.alerts.triggerRestock({ sku: "X", quantity: 5000 });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/vendors/sms-alert
//   // Request
//   {
//     "vendor_id": "vnd_888",
//     "order_id": "ord_999"
//   }
//   // Response
//   { "sms_sid": "SM12345", "status": "dispatched" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.vendors.sendSms({ vendorId: "v1", orderId: "o1" });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/audit/notifications
//   // Request
//   { "user_id": "usr_abc" }
//   // Response
//   { "logs": [{ "type": "email", "sent_at": "..." }] }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const logs = await client.audit.getLogs({ userId: "usr_1" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/notifications/digest
//   // Request
//   { "user_id": "usr_99", "event": "comment", "data": "..." }
//   // Response
//   { "status": "buffered" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.notifications.sendDigestable({ userId: "u1", event: "comment" });
// --- End Payload ---

// --- Blueprint API Payload ---
// PUT /api/v1/preferences/update
//   // Request
//   {
//     "invoice": ["email"],
//     "shipping": ["sms", "push"]
//   }
//   // Response
//   { "status": "updated" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.preferences.update({ invoice: ["email"] });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/notifications/in-app?cursor=base64_string
//   // Request
//   {}
//   // Response
//   {
//     "data": [{ "id": "123", "msg": "Hello" }],
//     "next_cursor": "base64_string"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const feed = await client.notifications.getInAppFeed({ cursor: "abc" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/sequences/enroll
//   // Request
//   { "user_id": "u1", "sequence_id": "seq_tax_doc" }
//   // Response
//   { "status": "enrolled" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.sequences.enroll({ userId: "u1", sequence: "tax" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/alerts/escalate
//   // Request
//   {
//     "user_id": "u1",
//     "message": "Server Rack Overheating"
//   }
//   // Response
//   { "status": "escalation_started" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.alerts.triggerEscalation({ userId: "u1", message: "Urgent" });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/notifications/msg_123/trace
//   // Request
//   {}
//   // Response
//   { "spans": ["queued", "rendered", "dispatched", "delivered"] }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const trace = await client.notifications.getTrace({ messageId: "msg_123" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/notifications/attach
//   // Request
//   { "file_key": "invoices/inv_123.pdf", "expires_in": 3600 }
//   // Response
//   { "url": "https://s3.../inv_123.pdf?sig=..." }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const link = await client.notifications.generateAttachmentLink({ fileKey: "key.pdf" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/notifications/localize
//   // Request
//   { "key": "welcome_msg", "locale": "fr-CA" }
//   // Response
//   { "text": "Bienvenue" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const text = await client.localization.translate({ key: "welcome", locale: "fr-CA" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/alerts/emergency-override
//   // Request
//   { "message": "System going down in 5 mins", "bypass_dnd": true }
//   // Response
//   { "status": "broadcasting" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.alerts.fireEmergency({ message: "Down", bypassDnd: true });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/organizations/broadcast
//   // Request
//   { "org_id": "org_111", "message": "Policy Update" }
//   // Response
//   { "status": "processing", "estimated_reach": 5000 }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.organizations.broadcast({ orgId: "o1", message: "Update" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/integrations/slack/dispatch
//   // Request
//   { "target": "channel_123", "action": "approve_po" }
//   // Response
//   { "status": "sent" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.integrations.sendSlackAction({ channel: "c1", action: "approve" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/push/web/subscribe
//   // Request
//   { "endpoint": "https://fcm...", "keys": { "p256dh": "...", "auth": "..." } }
//   // Response
//   { "status": "subscribed" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.push.subscribeWeb({ endpoint: "url", keys: { ... } });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/events/ingest
//   // Request
//   { "source": "erp", "event_type": "erp.shipped", "data": { "tracking": "123" } }
//   // Response
//   { "status": "accepted" }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.events.ingest({ source: "erp", type: "shipped", data: {} });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/notifications/ab-test/stats
//   // Request
//   { "campaign_id": "camp_55" }
//   // Response
//   { "variant_a": { "clicks": 150 }, "variant_b": { "clicks": 200 } }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const stats = await client.notifications.getAbTestStats({ campaignId: "c1" });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/firehose/status
//   // Request
//   { "tenant_id": "t1" }
//   // Response
//   // (Streams ndjson over HTTP or gRPC)
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const stream = client.firehose.subscribeDeliveryStatus();
//   stream.on("data", (event) => console.log(event));
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/notifications/dispatch
//   // Request
//   {
//     "recipient_id": "usr_948",
//     "event_type": "order.shipped",
//     "payload": {"order_id": "ord_123"}
//   }
//   // Response
//   {
//     "dispatch_id": "dsp_777",
//     "status": "queued_for_routing"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.notifications.dispatch({ recipientId: "usr_948", eventType: "order.shipped", payload: {} });
// --- End Payload ---

// --- Blueprint API Payload ---
// PUT /api/v1/notifications/preferences/fallback
//   // Request
//   {
//     "primary": "sms",
//     "fallback": "email",
//     "timeout_ms": 5000
//   }
//   // Response
//   {
//     "id": "pref_11",
//     "status": "updated"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.notifications.updateFallbackPrefs({ primary: "sms", fallback: "email", timeoutMs: 5000 });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/webhooks/subscriptions
//   // Request
//   {
//     "target_url": "https://erp.corp.com/wh",
//     "events": ["order.created", "inventory.updated"]
//   }
//   // Response
//   {
//     "id": "sub_99",
//     "secret": "whsec_xyz123"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.webhooks.createSubscription({ targetUrl: "https://erp.corp.com/wh", events: ["order.created"] });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/notifications/anomalies
//   // Request
//   {}
//   // Response
//   {
//     "data": [
//       {"anomaly_id": "anm_1", "metric": "checkout_rate", "severity": "critical"}
//     ]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.notifications.listAnomalies();
// --- End Payload ---

// --- Blueprint API Payload ---
// PUT /api/v1/templates/order_confirmation
//   // Request
//   {
//     "subject": "Order {{ order.id }} Confirmed",
//     "body": "<h1>Thanks {{ user.name }}</h1>"
//   }
//   // Response
//   {
//     "id": "tpl_88",
//     "status": "compiled"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.templates.update("order_confirmation", { subject: "...", body: "..." });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/emails/send
//   // Request
//   {
//     "to": "buyer@corp.com",
//     "template_id": "tpl_88",
//     "attachments": [{"filename": "invoice.pdf", "url": "s3://..."}]
//   }
//   // Response
//   {
//     "message_id": "msg_aws_123",
//     "status": "sent"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.emails.send({ to: "buyer@corp.com", templateId: "tpl_88", attachments: [] });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/devices/register
//   // Request
//   {
//     "device_token": "token_abc",
//     "platform": "ios"
//   }
//   // Response
//   {
//     "id": "dev_1",
//     "status": "registered"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.devices.register({ deviceToken: "token_abc", platform: "ios" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/sms/send
//   // Request
//   {
//     "phone": "+1234567890",
//     "message": "Your approval code is 12345"
//   }
//   // Response
//   {
//     "provider_id": "msg_999",
//     "status": "queued"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.sms.send({ phone: "+1234567890", message: "Code: 12345" });
// --- End Payload ---

// --- Blueprint API Payload ---
// PUT /api/v1/tenant/limits
//   // Request
//   {
//     "email_per_second": 50,
//     "sms_per_second": 10
//   }
//   // Response
//   {
//     "status": "applied"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.tenants.updateLimits({ emailPerSecond: 50, smsPerSecond: 10 });
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const receipts = await client.notifications.getReceipts({ messageId: "msg_123" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/approvals/request
//   // Request
//   {
//     "cart_id": "crt_555",
//     "manager_id": "usr_mgr"
//   }
//   // Response
//   {
//     "status": "approval_routed"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.approvals.request({ cartId: "crt_555", managerId: "usr_mgr" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/broadcasts
//   // Request
//   {
//     "segment_id": "seg_all_vendors",
//     "message": "System maintenance at 2AM UTC."
//   }
//   // Response
//   {
//     "job_id": "job_992",
//     "estimated_recipients": 150000
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.broadcasts.send({ segmentId: "seg_all_vendors", message: "..." });
// --- End Payload ---

// --- Blueprint API Payload ---
// PUT /api/v1/suppliers/alerts/config
//   // Request
//   {
//     "digest_frequency": "hourly",
//     "events": ["po.created", "inventory.low"]
//   }
//   // Response
//   {
//     "status": "configured"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.suppliers.updateAlertConfig({ digestFrequency: "hourly", events: ["po.created"] });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/ws/notifications
//   // Connection Upgrade to WebSocket
//   // Incoming JSON Message
//   {
//     "type": "subscribe",
//     "room": "quote_123"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const ws = client.notifications.connectWebSocket();
//   ws.on("quote_updated", (data) => console.log(data));
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/integrations/slack/webhook
//   // Request
//   {
//     "channel_id": "C12345",
//     "webhook_url": "https://hooks.slack.com/..."
//   }
//   // Response
//   {
//     "status": "connected"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.integrations.addChatWebhook({ provider: "slack", webhookUrl: "https://..." });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/sla/breaches
//   // Response
//   {
//     "breaches": [{"order_id": "ord_99", "hours_overdue": 4}]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const breaches = await client.sla.getBreaches();
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/users/usr_1/optimal_channel
//   // Response
//   {
//     "recommended_channel": "sms",
//     "confidence": 0.89
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const channel = await client.notifications.getOptimalChannel({ userId: "usr_1" });
// --- End Payload ---

// --- Blueprint API Payload ---
// PATCH /api/v1/orders/ord_123/status
//   // Request
//   {
//     "status": "shipped",
//     "tracking_number": "1Z9999"
//   }
//   // Response
//   {
//     "status": "updated"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.orders.updateStatus("ord_123", { status: "shipped" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/alerts/restock
//   // Request
//   {
//     "sku": "SEM-998",
//     "email": "buyer@corp.com"
//   }
//   // Response
//   {
//     "status": "subscribed"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.alerts.subscribeRestock({ sku: "SEM-998", email: "buyer@corp.com" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/rfq/quote_99/comments
//   // Request
//   {
//     "text": "Can we do 10% off for 1000 units?"
//   }
//   // Response
//   {
//     "id": "cmt_1",
//     "status": "posted"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.rfq.addComment("quote_99", { text: "Can we do 10% off?" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/notifications/schedule
//   // Request
//   {
//     "template_id": "tpl_bf",
//     "run_at": "2024-11-01T09:00:00Z"
//   }
//   // Response
//   {
//     "job_id": "job_11"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.notifications.schedule({ templateId: "tpl_bf", runAt: "2024-11-01T09:00:00Z" });
// --- End Payload ---

// --- Blueprint API Payload ---
// PUT /api/v1/users/usr_1/timezone
//   // Request
//   {
//     "timezone": "America/New_York",
//     "quiet_hours_start": "22:00",
//     "quiet_hours_end": "08:00"
//   }
//   // Response
//   {
//     "status": "updated"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.users.updateTimePreferences("usr_1", { timezone: "America/New_York", quietHoursStart: "22:00" });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/notifications/failed
//   // Response
//   {
//     "failed_jobs": [{"id": "dsp_1", "attempts": 3}]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const failed = await client.notifications.getFailed();
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/translations/upload
//   // Request
//   {
//     "locale": "fr-FR",
//     "content": "order_confirmed = Votre commande {$orderId} est confirmée."
//   }
//   // Response
//   {
//     "status": "loaded"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.translations.upload({ locale: "fr-FR", content: "..." });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/auth/login
//   // Request
//   {
//     "email": "admin@corp.com",
//     "password": "..."
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const devices = await client.auth.getDevices();
// --- End Payload ---

// --- Blueprint API Payload ---
// PUT /api/v1/tenant/smtp
//   // Request
//   {
//     "host": "smtp.sendgrid.net",
//     "port": 587,
//     "user": "apikey",
//     "pass": "..."
//   }
//   // Response
//   {
//     "status": "verified_and_saved"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.tenant.setSmtp({ host: "...", port: 587, user: "...", pass: "..." });
// --- End Payload ---

// --- Blueprint API Payload ---
// PUT /api/v1/webhooks/config/redaction
//   // Request
//   {
//     "redact_keys": ["credit_card", "ssn"],
//     "mask_char": "*"
//   }
//   // Response
//   {
//     "status": "updated"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.webhooks.updateRedactionRules({ redactKeys: ["ssn", "cc"] });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/preferences/unsubscribe
//   // Request
//   {
//     "email": "buyer@corp.com",
//     "category": "marketing"
//   }
//   // Response
//   {
//     "status": "unsubscribed"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.preferences.unsubscribe({ email: "buyer@corp.com", category: "marketing" });
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const clicks = await client.notifications.getClicks({ messageId: "msg_123" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/siem/setup
//   // Request
//   {
//     "siem_endpoint": "https://splunk.corp.com/hec",
//     "token": "..."
//   }
//   // Response
//   {
//     "status": "active"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.siem.setup({ siemEndpoint: "...", token: "..." });
// --- End Payload ---

