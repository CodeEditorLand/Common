//! # Telemetry::Traceparent::Parse::IsLowerHex: true when Value is exactly Length lowercase hex digits

/// True when `Value` is exactly `Length` lowercase hex digits.
pub(super) fn Fn(Value: &str, Length: usize) -> bool {
	Value.len() == Length
		&& Value
			.bytes()
			.all(|Byte| Byte.is_ascii_digit() || (b'a'..=b'f').contains(&Byte))
}
