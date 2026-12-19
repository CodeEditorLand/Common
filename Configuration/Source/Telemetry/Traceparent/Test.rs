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
//!   `RejectsAllZeroIdentifiers`, `RejectsUppercaseHex`,
//!   `SamplesOnTheLowBit`.

use super::{Build, Parse};

/// A 32-hex sample trace ID.
const Trace:&str = "4bf92f3577b34da6a3ce929d0e0e4736";

/// A 16-hex sample span ID.
const Span:&str = "00f067aa0ba902b7";

/// `Build::Fn` produces a header that parses with 32-hex trace ID, 16-hex span
/// ID and the sampled flag set.
#[test]
fn RoundTrip() {
	let Header = Build::Fn();

	let Decoded = Parse::Fn(&Header).expect("parse");

	assert_eq!(Decoded.TraceID.len(), 32);

	assert_eq!(Decoded.ParentSpanID.len(), 16);

	assert!(Decoded.Sampled);
}

/// Empty, non-numeric, short and version-`01` headers are rejected.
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
	assert!(Parse::Fn(&format!("00-{}-{Span}-01", "0".repeat(32))).is_none());

	assert!(Parse::Fn(&format!("00-{Trace}-{}-01", "0".repeat(16))).is_none());
}

/// The specification requires lowercase hex; uppercase is a malformed header,
/// not an equivalent spelling.
#[test]
fn RejectsUppercaseHex() {
	assert!(
		Parse::Fn(&format!("00-{}-{Span}-01", Trace.to_uppercase())).is_none()
	);

	assert!(
		Parse::Fn(&format!("00-{Trace}-{}-01", Span.to_uppercase())).is_none()
	);
}

/// The sampled bit is the least significant flag bit: `03` is sampled, `02`
/// is not. A one-character or non-hex flags field is rejected.
#[test]
fn SamplesOnTheLowBit() {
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
