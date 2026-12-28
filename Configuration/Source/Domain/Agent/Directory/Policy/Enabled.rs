//! # Agent::Directory::Policy::Enabled: Whether a toggle variable leaves its row switched on

/// Whether a toggle variable leaves its row switched on.
pub fn Fn(Toggle:&str) -> bool {

	if Toggle.is_empty() {
		return true;
	}

	match Hosted::Environment::Read::String(Toggle) {
		Some(Value) => {
			!matches!(
				Value.to_ascii_lowercase().as_str(),

				"0" | "false" | "off" | "no"
			)
		},

		None => true,
	}
}
