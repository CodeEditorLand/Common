//! # Telemetry::Traceparent: the W3C trace-context header
//!
//! ## Contract
//!
//! - `TraceID::Fn() -> String`: returns the process trace ID reused at every
//!   tier-crossing emit/RPC site so `trace_id` stays stable while each emit
//!   mints a fresh `span_id`.
//! - `Build::Fn() -> String` and `Parse::Fn(&str) ->
//!   Option<Decoded::TraceparentDecoded>` own the header format and its
//!   rejection.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Parse` owns malformed-header
//!   rejection and `Test` covers round-trip and rejection.
//!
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
