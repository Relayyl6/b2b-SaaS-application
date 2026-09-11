# Notifications Service

## Upcoming Implementations

### Actual Notification Delivery
**The Gap**: Our order_expiration_worker successfully detects abandoned carts and asks the AI for a targeted discount, but it currently just publishes that to Redis.
**The Fix**: The notifications microservice needs a worker to consume these AI-generated discounts (and standard order confirmations) and "send" the actual emails or Slack/webhook alerts to the B2B buyers.
