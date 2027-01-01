//! # Telemetry: the shared telemetry surface for every Rust Element
//!
//! ## Contract
//!
//! - Schema index: declares the `Telemetry` namespace and its `Allowed`,
//!   `Capture`, `Client`, `Configuration`, `Consent`, `Delivery`,
//!   `EmitOTLPSpan`, `Initialize`, `Schema`, `Tier` and `Traceparent` children
//!   only.
//! - `MUST NOT` define items here; each child owns its behaviour and refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Allowed` owns the gates,
//!   `Configuration` the environment names, `Capture` and `EmitOTLPSpan` the
//!   OTLP emit paths, `Consent` the typed telemetry-level decision and
//!   `Delivery` the consent-gated off-device sender.
//! - Dev capture is a no-op unless the build has `debug_assertions` and the
//!   runtime gates are open: `Allowed::OTLP::Fn` returns `false` otherwise.
//! - Off-device delivery requires runtime consent (`Consent::Allows`) and the
//!   runtime `Capture`/`Emit` gates (`Allowed::Delivery::Fn`); it does not
//!   require `debug_assertions`.
//! - Mountain keeps its own compile-time OTLP constants
//!   (`Binary/Build/Telemetry`); the other Elements import this module.

/// OTLP event, error and session-start shapes.
pub mod Capture;

/// `OnceLock` holding the calling tier for span/event enrichment.
pub mod Client;

/// Runtime telemetry configuration reader.
pub mod Configuration;

/// Runtime telemetry consent decision (level and product switch).
pub mod Consent;

/// Consent-gated off-device telemetry delivery.
pub mod Delivery;

/// Raw HTTP OTLP span exporter.
pub mod EmitOTLPSpan;

/// Telemetry initialization (call once during boot).
pub mod Initialize;

/// Per-pipe gate checks (`OTLP`, `Cached`).
pub mod Allowed;

/// One authored telemetry schema: events, typed properties, severity/privacy
/// and OTel/1DS mappings.
pub mod Schema;

/// Enum identifying the calling sidecar (Air, Echo, Rest, etc.).
pub mod Tier;

/// W3C Traceparent header for distributed tracing.
pub mod Traceparent;
