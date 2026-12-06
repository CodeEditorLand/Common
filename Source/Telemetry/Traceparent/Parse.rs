//! # Telemetry::Traceparent::Parse: parse an incoming header
//!
//! Returns `None` unless the input matches the W3C version-00 layout: four
//! dash-separated parts, a 32-hex trace ID and a 16-hex parent span ID.
//!
//! Exports: `Fn`.

use super::{Decoded, Sampled, Version};

/// Parse a `traceparent` header value. Returns `None` if the input
/// doesn't match the W3C version-00 layout.
pub fn Fn(Header:&str) -> Option<Decoded::Struct> {
	let Parts:Vec<&str> = Header.split('-').collect();

	if Parts.len() != 4 {
		return None;
	}

	if Parts[0] != Version::Const {
		return None;
	}

	if Parts[1].len() != 32 || !Parts[1].chars().all(|C| C.is_ascii_hexdigit())
	{
		return None;
	}

	if Parts[2].len() != 16 || !Parts[2].chars().all(|C| C.is_ascii_hexdigit())
	{
		return None;
	}

	let Sampled = Parts[3] == Sampled::Const || Parts[3] == "01";

	Some(Decoded::Struct {
		TraceID:Parts[1].to_string(),
		ParentSpanID:Parts[2].to_string(),
		Sampled,
	})
}
