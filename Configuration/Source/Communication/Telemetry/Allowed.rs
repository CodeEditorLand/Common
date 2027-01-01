//! # Telemetry::Allowed: the compile-time and runtime gates
//!
//! ## Contract
//!
//! - Schema index: declares the `Allowed` relation and its `Cached` and `OTLP`
//!   children only, plus the `Delivery` off-device gate.
//! - `MUST NOT` define items here; each child owns its gate and its refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Allowed::Cached` reads the
//!   settings once, `Allowed::OTLP` decides the dev capture pipe and
//!   `Allowed::Delivery` the consent-gated delivery pipe.

/// The cached configuration, read once per process.
pub mod Cached;

/// The off-device delivery gate.
pub mod Delivery;

/// The OTLP pipe gate.
pub mod OTLP;
