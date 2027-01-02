//! # Telemetry::Schema::Render::Intern: intern one string into the shared projection pool

/// Intern one string into the shared pool and return its `u16` index.
pub(super) fn Fn(Pool: &mut Vec<String>, Value: &str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| Each == Value) {
		return Index as u16;
	}

	Pool.push(Value.to_string());

	(Pool.len() - 1) as u16
}
