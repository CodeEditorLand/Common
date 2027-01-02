//! # Transport::Policy::Render::Writer::PoolIndex: intern one authored static string into the shared Rust projection pool

/// Intern one authored static string into the shared Rust projection pool.
pub fn Fn(Pool: &mut Vec<&'static str>, Value: &'static str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}
