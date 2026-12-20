//! # Telemetry::Traceparent::Parse: parse an incoming header
//!
//! ## Contract
//!
//! - `Fn(Header) -> Option<Decoded::Struct>`: parses a W3C version-00
//!   `traceparent` (four dash-separated parts, 32-hex trace ID, 16-hex parent
//!   span ID, two-hex flags) and sets `Sampled` from the least significant flag
//!   bit (`03` sampled, `02` not).
//! - Refuses a header that is not four parts, a version other than `00`, an
//!   all-zero trace or span ID, uppercase or wrong-length hex, or a flags field
//!   that is not two lowercase hex digits (mechanism: `Option` returned as
//!   `None`).
//!
//! ## Limits
//!
//! - Does not accept future versions; their layout may differ.
//! - Ignores flag bits above the least significant bit, so any two-hex flags
//!   value with bit 0 clear parses as unsampled.
//!
//! Implementation detail: `IsLowerHex` and `IsNonZeroHex` are private helpers
//! used only by `Fn`.

use super::{Decoded, Version};

/// True when `Value` is exactly `Length` lowercase hex digits.
fn IsLowerHex(Value:&str, Length:usize) -> bool {

	Value.len() == Length
		&& Value
			.bytes()
			.all(|Byte| Byte.is_ascii_digit() || (b'a'..=b'f').contains(&Byte))
}

/// True when at least one hex digit is not `0`.
fn IsNonZeroHex(Value:&str) -> bool { Value.bytes().any(|Byte| Byte != b'0') }

/// Parse a `traceparent` header value. Returns `None` if the input does not
/// match the W3C version-00 layout.
pub fn Fn(Header:&str) -> Option<Decoded::Struct> {

	let Parts:Vec<&str> = Header.split('-').collect();

	if Parts.len() != 4 {
		return None;
	}

	if Parts[0] != Version::Const {
		return None;
	}

	if !IsLowerHex(Parts[1], 32) || !IsNonZeroHex(Parts[1]) {
		return None;
	}

	if !IsLowerHex(Parts[2], 16) || !IsNonZeroHex(Parts[2]) {
		return None;
	}

	if !IsLowerHex(Parts[3], 2) {
		return None;
	}

	let Flags = u8::from_str_radix(Parts[3], 16).ok()?;

	Some(Decoded::Struct {
		ParentSpanID:Parts[2].to_string(),

		Sampled:Flags & 0x01 != 0,

		TraceID:Parts[1].to_string(),
	})
}
