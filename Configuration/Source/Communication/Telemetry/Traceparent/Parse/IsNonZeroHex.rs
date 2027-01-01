//! # Telemetry::Traceparent::Parse::IsNonZeroHex: true when at least one hex digit is not 0

/// True when at least one hex digit is not `0`.
pub(super) fn Fn(Value: &str) -> bool { Value.bytes().any(|Byte| Byte != b'0') }
