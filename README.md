# Commerce-as-a-Service Platform

A robust, multi-tenant B2B Commerce-as-a-Service (CaaS) platform built with Rust and PostgreSQL. This platform provides merchants and developers the infrastructure to provision and run storefronts, manage catalogs, process orders, handle payments, and coordinate fulfillment as a service.

## Architecture & Microservices

The platform is designed around an event-driven microservices architecture using Redis/RabbitMQ for pub-sub and Saga pattern orchestration.

*   **`order-service`**: Orchestrates a **distributed Saga pattern** coordinating payment and inventory services, executing compensating transactions on failure, and handling tax and pricing calculations.
*   **`inventory-management`**: Uses asynchronous background workers to handle stock reservations, time-to-live (TTL) on reserved items, and responds to distributed Saga events.
*   **`supplier-management`**: Implements a dynamic commission tier engine that evaluates a vendor's expected monthly volume during onboarding to assign custom pricing tiers (e.g., Pro, Enterprise).
*   **`logistics`**: Contains custom routing algorithms to automatically determine the most efficient warehouse to fulfill shipments.
*   **`analytics`**: Dynamically constructs complex SQL queries to aggregate and window time-series metrics based on merchant requests. 
*   **`payments`**: Handles complex external integrations, including Stripe webhook validation, automated refunds, and payment transfers.
*   **`tenant-management`**: Manages B2B multi-tenancy configurations, handling dynamic feature flags, API key generation/revocation, and custom webhook rate-limit configurations per tenant.
*   **`user-management`**: Implements JWT authentication, Role-Based Access Control (RBAC), password resets, and email verification workflows.
*   **`product-catalog`**: Handles bulk product creation and secure direct-to-cloud asset uploads (e.g., generating signed Cloudinary upload tokens).
*   **`notifications`**: Manages granular user notification preferences and multi-device push notification registrations.
*   **`api-gateway`**: Acts as a central proxy handling tenant resolution and global request routing across the microservices.

## Tech Stack

*   **Backend:** Rust (Actix-Web)
*   **Database:** PostgreSQL (SQLx)
*   **Event Bus:** Redis & RabbitMQ
*   **Authentication:** JWT
*   **Payments:** Stripe Connect

## Design Philosophy

The administration UI follows a dual-register design philosophy:
1. **First-run onboarding**: A warm, guided checklist experience to help merchants connect payment providers, add products, and configure storefront domains.
2. **Day-30 operations**: A high-density, dark-mode-first operator environment emphasizing speed, bulk actions, and deep financial data trust (modeled after Stripe and Shopify Polaris).

For more detailed design principles and UI instructions, refer to `AGENTS.md` and `CLAUDE.md`.
