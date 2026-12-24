//! # Telemetry::EmitOTLPSpan::Span::Test::StatusIsUnset: the status is Unset

use super::Support::Row;

/// The exporter has no outcome evidence, so the status is Unset, not Ok and
/// not an error guessed from the name.
#[test]
fn Fn() {
	assert_eq!(Row::Fn("file:error", &[])["status"]["code"], 0);
}
