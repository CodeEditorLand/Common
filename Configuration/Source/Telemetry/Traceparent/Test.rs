//! # Telemetry::Traceparent::Test: header round-trip and rejection
//!
//! ## What this is
//!
//! The test-only module covering `Build`/`Parse` round-trip and rejection
//! cases; test identities preserved: `RoundTrip`, `RejectsMalformed`,
//! `RejectsAllZeroIdentifiers`, `RejectsUppercaseHex`, `SamplesOnTheLowBit`.
//!
//! ## What it refuses
//!
//! - Nothing: it is test-only; malformed headers, all-zero ids, uppercase hex
//!   and wrong-length or non-hex flags are asserted to be rejected.

use super::{Build, Parse};

const TRACE:&str = "4bf92f3577b34da6a3ce929d0e0e4736";

const SPAN:&str = "00f067aa0ba902b7";

#[test]
fn RoundTrip() {
	let Header = Build::Fn();

	let Decoded = Parse::Fn(&Header).expect("parse");

	assert_eq!(Decoded.TraceID.len(), 32);

	assert_eq!(Decoded.ParentSpanID.len(), 16);

	assert!(Decoded.Sampled);
}

#[test]
fn RejectsMalformed() {
	assert!(Parse::Fn("").is_none());

	assert!(Parse::Fn("not-a-valid-header").is_none());

	assert!(Parse::Fn("00-tooshort-00f067aa0ba902b7-01").is_none());

	assert!(
		Parse::Fn("01-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01")
			.is_none()
	);
}

/// W3C forbids an all-zero trace ID or span ID: every such crossing would
/// otherwise collapse into one accidental trace.
#[test]
fn RejectsAllZeroIdentifiers() {
	assert!(Parse::Fn(&format!("00-{}-{SPAN}-01", "0".repeat(32))).is_none());

	assert!(Parse::Fn(&format!("00-{TRACE}-{}-01", "0".repeat(16))).is_none());
}

/// The specification requires lowercase hex; uppercase is a malformed header,
/// not an equivalent spelling.
#[test]
fn RejectsUppercaseHex() {
	assert!(
		Parse::Fn(&format!("00-{}-{SPAN}-01", TRACE.to_uppercase())).is_none()
	);

	assert!(
		Parse::Fn(&format!("00-{TRACE}-{}-01", SPAN.to_uppercase())).is_none()
	);
}

/// The sampled bit is the least significant flag bit: `03` is sampled, `02`
/// is not. A one-character or non-hex flags field is rejected.
#[test]
fn SamplesOnTheLowBit() {
	assert!(
		Parse::Fn(&format!("00-{TRACE}-{SPAN}-03")).expect("parse").Sampled
	);

	assert!(
		!Parse::Fn(&format!("00-{TRACE}-{SPAN}-02")).expect("parse").Sampled
	);

	assert!(
		!Parse::Fn(&format!("00-{TRACE}-{SPAN}-00")).expect("parse").Sampled
	);

	assert!(Parse::Fn(&format!("00-{TRACE}-{SPAN}-3")).is_none());

	assert!(Parse::Fn(&format!("00-{TRACE}-{SPAN}-0x")).is_none());
}
