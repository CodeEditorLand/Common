//! # Telemetry::EmitOTLPSpan::Span::Test: OTLP span payload tests
//!
//! ## Contract
//!
//! - `UsesTheOTLPFieldNames`, `StatusIsUnset`, `EscapesAttributesAndName`,
//!   `CarriesTheProducerVersion`: the payload uses the OTLP field names,
//!   carries an `Unset` status, escapes strings, and stamps the producer
//!   version.

/// Shared test fixture: one span object inside a payload.
mod Support;

mod UsesTheOTLPFieldNames;

mod StatusIsUnset;

mod EscapesAttributesAndName;

mod CarriesTheProducerVersion;
