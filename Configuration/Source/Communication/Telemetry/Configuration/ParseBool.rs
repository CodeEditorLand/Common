//! # Telemetry::Configuration::ParseBool: parse one telemetry switch

/// Parse one telemetry switch.
///
/// Returns `None` for a value that is neither a recognised truth nor a
/// recognised falsehood. An unrecognised value must never open a gate: a typo
/// (`flase`) or an empty string is not consent.
pub(super) fn Fn(Value:&str) -> Option<bool> {

	Hosted::Text::Flag::Parse(Value)
}
