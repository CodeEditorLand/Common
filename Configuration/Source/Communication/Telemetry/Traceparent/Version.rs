//! # Telemetry::Traceparent::Version: the W3C version spelling
//!
//! ## Contract
//!
//! - `Const` is the W3C version-00 field spelling `00`.
//!
//! ## Limits
//!
//! - Nothing at this level: one constant; `Parse` owns rejecting any other
//!   version and `Build` owns assembling the header.

/// W3C version 00.
pub const Const: &str = "00";
