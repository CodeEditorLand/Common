//! # Agent::Directory::Policy::Enabled: Whether a toggle variable leaves its row switched on

/// Whether a toggle variable leaves its row switched on.
pub fn Fn(Toggle:&str) -> bool {

	if Toggle.is_empty() {
		return true;
	}

	match std::env::var(Toggle) {
		Ok(Value) => {
			!matches!(
				Value.to_ascii_lowercase().as_str(),

				"0" | "false" | "off" | "no"
			)
		},

		Err(_) => true,
	}
}
