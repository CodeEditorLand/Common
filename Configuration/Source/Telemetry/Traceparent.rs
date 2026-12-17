//! # Telemetry::Traceparent: the W3C trace-context header
//!
//! ## What this is
//!
//! The W3C `version-traceid-parentid-flags` trace-context header used at
//! every tier-crossing emit/RPC site; the process reuses one
//! `EmitOTLPSpan::TraceID::Fn` value so `trace_id` stays stable while each
//! emit mints a fresh `span_id`.
//!
//! ## What it refuses
//!
//! - Malformed headers: `Traceparent::Parse` owns rejection; tests cover
//!   round-trip and rejection.
//! Schema index: `Traceparent` declares the `Traceparent` relation and its
//! children.

/// Build a header for an outgoing crossing.
pub mod Build;

/// The decoded crossing-id pair.
pub mod Decoded;

/// Parse an incoming header.
pub mod Parse;

/// The sampled-flag spelling.
pub mod Sampled;

/// The trace ID this process reports.
pub mod TraceID;

/// The version-00 spelling.
pub mod Version;

/// Header round-trip and rejection tests.
#[cfg(test)]
pub mod Test;
