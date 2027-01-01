//! # Telemetry::EmitOTLPSpan::Span::Test::UsesTheOTLPFieldNames: the payload spells traceId and spanId

/// The payload spells the identifiers `traceId` and `spanId`, the OTLP JSON
/// names; a schema-validating collector drops any other spelling.
#[test]
fn Fn() {

	let Span = Row::Fn("ipc:request", &[]);

	assert_eq!(Span["traceId"], "trace");

	assert_eq!(Span["spanId"], "span");

	assert!(Span.get("traceID").is_none());

	assert!(Span.get("spanID").is_none());
}

use super::Support::Row;
