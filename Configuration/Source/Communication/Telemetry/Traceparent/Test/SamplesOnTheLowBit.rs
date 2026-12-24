//! # Telemetry::Traceparent::Test::SamplesOnTheLowBit: the sampled bit is the least significant flag bit

use super::super::Parse;
use super::Span::Const as Span;
use super::Trace::Const as Trace;

/// The sampled bit is the least significant flag bit: `03` is sampled, `02`
/// is not. A one-character or non-hex flags field is rejected.
#[test]
fn Fn() {
	assert!(
		Parse::Fn(&format!("00-{Trace}-{Span}-03")).expect("parse").Sampled
	);

	assert!(
		!Parse::Fn(&format!("00-{Trace}-{Span}-02")).expect("parse").Sampled
	);

	assert!(
		!Parse::Fn(&format!("00-{Trace}-{Span}-00")).expect("parse").Sampled
	);

	assert!(Parse::Fn(&format!("00-{Trace}-{Span}-3")).is_none());

	assert!(Parse::Fn(&format!("00-{Trace}-{Span}-0x")).is_none());
}
