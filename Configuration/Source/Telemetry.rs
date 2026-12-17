//! # Telemetry - shared dual-pipe (PostHog + OTLP) for every Rust Element
//!
//! ## What this is
//!
//! The single source of truth for the sidecar telemetry surface: tier,
//! runtime configuration, gates, PostHog client and captures, raw HTTP OTLP
//! exporter, traceparent header and tier-tagged boot. Mountain keeps its own
//! compile-time-baked plugin; every other Element reads configuration at
//! runtime through this module.
//!
//! ## What it refuses
//!
//! - A release build: capture functions are no-ops via
//!   `cfg!(debug_assertions)`, and runtime `Capture=false` or per-pipe toggles
//!   short-circuit them.
//! Schema index: `Telemetry` declares the `Telemetry` namespace and its
//! children.

/// PostHog capture: event, error and session-start shapes.
pub mod Capture;

/// `OnceLock<posthog_rs::Client>` singleton.
pub mod Client;

/// Runtime telemetry configuration reader.
pub mod Configuration;

/// Stable per-machine identity provider.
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
