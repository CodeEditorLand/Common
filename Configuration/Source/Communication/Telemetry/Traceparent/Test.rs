//! # Telemetry::Traceparent::Test: header round-trip and rejection
//!
//! ## Contract
//!
//! - Proves `Build::Fn` output parses back through `Parse::Fn` with a 32-hex
//!   `TraceID`, a 16-hex `ParentSpanID` and `Sampled` set.
//! - Proves `Parse::Fn` rejects malformed layouts, version `01`, all-zero
//!   identifiers, uppercase hex, and wrong-length or non-hex flags.
//!
//! ## Limits
//!
//! - Test-only module (`#[cfg(test)]`); no runtime code.
//! - Preserves test identities `RoundTrip`, `RejectsMalformed`,
//!   `RejectsAllZeroIdentifiers`, `RejectsUppercaseHex`, `SamplesOnTheLowBit`.

/// A 32-hex sample trace ID.
mod Trace;

/// A 16-hex sample span ID.
mod Span;

/// `Build::Fn` produces a header that parses with 32-hex trace ID, 16-hex span
/// ID and the sampled flag set.
mod RoundTrip;

/// Empty, non-numeric, short and version-`01` headers are rejected.
mod RejectsMalformed;

/// W3C forbids an all-zero trace ID or span ID.
mod RejectsAllZeroIdentifiers;

/// The specification requires lowercase hex.
mod RejectsUppercaseHex;

/// The sampled bit is the least significant flag bit.
mod SamplesOnTheLowBit;
