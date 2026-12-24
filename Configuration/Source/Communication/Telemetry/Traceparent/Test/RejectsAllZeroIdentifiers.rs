//! # Telemetry::Traceparent::Test::RejectsAllZeroIdentifiers: W3C forbids an all-zero trace or span ID

use super::super::Parse;
use super::Span::Const as Span;
use super::Trace::Const as Trace;

/// W3C forbids an all-zero trace ID or span ID: every such crossing would
/// otherwise collapse into one accidental trace.
#[test]
fn Fn() {
	assert!(Parse::Fn(&format!("00-{}-{Span}-01", "0".repeat(32))).is_none());

	assert!(Parse::Fn(&format!("00-{Trace}-{}-01", "0".repeat(16))).is_none());
}
