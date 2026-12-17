//! # Telemetry::Traceparent::Sampled: the sampled flag
//!
//! ## What this is
//!
//! The sampled flag of a W3C traceparent header, spelled `01`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is one constant; the traceparent builder owns
//!   validation of the assembled header.

/// The sampled flag set (`01`).
pub const Const:&str = "01";
