//! # Telemetry::Traceparent::Version: the W3C version spelling
//!
//! ## What this is
//!
//! The W3C traceparent version field, spelled `00`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is one constant; the traceparent builder owns
//!   validation of the assembled header.

/// W3C version 00.
pub const Const:&str = "00";
