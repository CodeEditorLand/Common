//! # Telemetry::Allowed: the compile-time and runtime gates
//!
//! ## Contract
//!
//! - Schema index: declares the `Allowed` relation and its `Cached` and `OTLP`
//!   children only.
//! - `MUST NOT` define items here; each child owns its gate and its refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Allowed::Cached` reads the
//!   settings once, `Allowed::OTLP` decides the OTLP pipe.

/// The cached configuration, read once per process.
pub mod Cached;

/// The OTLP pipe gate.
pub mod OTLP;
