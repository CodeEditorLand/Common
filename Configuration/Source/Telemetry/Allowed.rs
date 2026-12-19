//! # Telemetry::Allowed: the compile-time and runtime gates
//!
//! ## Contract
//!
//! - Schema index: declares the `Allowed` relation and its `Cached`, `OTLP` and
//!   `PostHog` children only.
//! - `MUST NOT` define items here; each child owns its gate and its refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Allowed::Cached` reads the
//!   settings once, `Allowed::OTLP` and `Allowed::PostHog` decide each pipe.

/// The cached configuration, read once per process.
pub mod Cached;

/// The OTLP pipe gate.
pub mod OTLP;

/// The PostHog pipe gate.
pub mod PostHog;
