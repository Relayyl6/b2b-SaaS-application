//! Shared cross-service contracts, central event store schemas, DTOs, and
//! service discovery constants.
//!
//! Every microservice in this workspace depends on `platform`, making
//! `platform::contracts` the single compile-time source of truth for:
//! - Central Event Store envelopes, event type names, and stream routing (`events`)
//! - Cross-service Analytics/CRM/Commerce/AI read DTOs (`analytics_dto`)
//! - Canonical microservice ports & URL resolution (`service_ports`)

pub mod analytics_dto;
pub mod events;
pub mod service_ports;
