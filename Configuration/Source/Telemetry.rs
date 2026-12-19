//! # Telemetry: the shared telemetry surface for every Rust Element
//!
//! ## Contract
//!
//! - Schema index: declares the `Telemetry` namespace and its `Allowed`,
//!   `Capture`, `Client`, `Configuration`, `DistinctID`, `EmitOTLPSpan`,
//!   `Initialize`, `Tier` and `Traceparent` children only.
//! - `MUST NOT` define items here; each child owns its behaviour and refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Allowed` owns the gates,
//!   `Configuration` the environment names, `Capture` and `EmitOTLPSpan` the
//!   two pipes.
//! - Capture is a no-op unless the build has `debug_assertions` and the runtime
//!   gates are open: `Allowed::OTLP::Fn` and `Allowed::PostHog::Fn` return
//!   `false` otherwise.
//! - Mountain keeps its own compile-time-baked `PostHogPlugin`
//!   (`Binary/Build/PostHogPlugin`); the other Elements import this module.

/// PostHog capture: event, error and session-start shapes.
pub mod Capture;

/// `OnceLock<posthog_rs::Client>` singleton.
pub mod Client;

/// Runtime telemetry configuration reader.
pub mod Configuration;

/// Stable dev distinct ID for the PostHog client.
pub mod DistinctID;

/// Raw HTTP OTLP span exporter.
pub mod EmitOTLPSpan;

/// Telemetry initialization (call once during boot).
pub mod Initialize;

/// Per-pipe gate checks (`PostHog`, `OTLP`, `Cached`).
pub mod Allowed;

/// Enum identifying the calling sidecar (Air, Echo, Rest, etc.).
pub mod Tier;

/// W3C Traceparent header for distributed tracing.
pub mod Traceparent;
