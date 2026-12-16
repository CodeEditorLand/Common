//! # Telemetry - shared dual-pipe (PostHog + OTLP) for every Rust Element
//!
//! Single source of truth for the sidecar telemetry surface. Mountain
//! keeps its own compile-time-baked `Binary/Build/PostHogPlugin/*`
//! (the build.rs `cargo:rustc-env` route guarantees release builds drop
//! every byte). All other Rust elements (Air, Echo, Rest, Grove, Mist,
//! SideCar) read configuration at runtime through this module:
//!
//! ```ignore
//! use CommonLibrary::Telemetry::{Initialize, Tier};
//! Initialize::Fn(Tier::Air);   // call once during boot
//! ```
//!
//! All capture functions are no-ops in release builds
//! (`cfg!(debug_assertions)`) and short-circuit on `Capture=false` / per-pipe
//! toggles at runtime.
//!
//! ## Layout (one export per file)
//!
//! - `Tier::Enum` - enum identifying the calling sidecar
//! - `Configuration::Struct` - the runtime settings
//! - `Configuration::Read::Fn` - runtime env read
//! - `Allowed::PostHog::Fn`, `Allowed::OTLP::Fn` - gates
//! - `Client::Static` - `OnceLock<posthog_rs::Client>`
//! - `Client::Tier::Static` - the tier that called `Initialize`
//! - `DistinctID::Fn` - stable per-machine identity
//! - `Capture::Event::Fn`, `Capture::Error::Fn`, `Capture::Session::Fn` -
//!   PostHog
//! - `EmitOTLPSpan::Span::Fn` - raw HTTP OTLP exporter
//! - `Initialize::Fn` - `Tier`-tagged boot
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
