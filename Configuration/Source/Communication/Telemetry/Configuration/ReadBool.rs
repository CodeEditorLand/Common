//! # Telemetry::Configuration::ReadBool: reads one boolean switch

/// Reads one boolean switch: unset uses `Fallback`, a set value is parsed by
/// `ParseBool::Fn`, and an unrecognised value reads as `false`.
pub(super) fn Fn(Key: &str, Fallback: bool) -> bool {
	match Hosted::Environment::Read::String(Key) {
		Some(Value) => {
			// Unreadable means disabled, not the fallback: an operator who set
			// the variable at all asked for an explicit answer, and an answer
			// this reader cannot parse is not permission to emit.
			super::ParseBool::Fn(&Value).unwrap_or(false)
		},

		None => Fallback,
	}
}
