//! # Telemetry::Schema::Lookup::IsCommand: private wire-command suffix validation helper

/// Whether a wire command suffix is non-empty and uses only command characters.
pub(super) fn Fn(Command: &str) -> bool {
	!Command.is_empty()
		&& Command.chars().all(|C| {
			C.is_ascii_alphanumeric()
				|| C == ':'
				|| C == '.'
				|| C == '_'
				|| C == '-'
		})
}
