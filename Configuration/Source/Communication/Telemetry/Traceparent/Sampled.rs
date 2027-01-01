//! # Telemetry::Traceparent::Sampled: the sampled flag
//!
//! ## Contract
//!
//! - `Const` is the sampled-flag field spelling `01`.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant; `Traceparent::Parse` owns validation
//!   of an incoming flags field and `Build` owns assembling the header.

/// The sampled flag set (`01`).
pub const Const: &str = "01";
