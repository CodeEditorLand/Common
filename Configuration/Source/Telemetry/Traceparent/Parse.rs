//! # Telemetry::Traceparent::Parse: parse an incoming header
//!
//! Returns `None` unless the input matches the W3C version-00 layout: four
//! dash-separated parts, a nonzero 32-hex trace ID, a nonzero 16-hex parent
//! span ID and a two-hex flags field.
//!
//! ## What it refuses
//!
//! - An all-zero identifier: W3C forbids it, and a zero trace ID would join
//!   every such crossing into one accidental trace.
//! - Uppercase hex: the specification requires lowercase.
//! - A future version: its layout may differ, so it is rejected explicitly
//!   rather than read as version 00.
//! - A flags field of any length but two, or any non-hex spelling.
//!
//! The sampled flag is the least significant bit of the flags field, so `03`
//! is sampled and `02` is not.
//!
//! Exports: `Fn`.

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
		TraceID:Parts[1].to_string(),

		ParentSpanID:Parts[2].to_string(),

		Sampled:Flags & 0x01 != 0,
	})
}
