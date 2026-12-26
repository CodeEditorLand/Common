//! # Probe::ExtensionScan::Policy::IsEnabled: Whether the switch environment key `Key` is set to an enabled value

/// Whether the switch environment key `Key` is set to an enabled value.
pub fn Fn(Key:&str) -> bool {

	match std::env::var(Key) {
		Ok(Value) => {
			super::super::Environment::EnabledValues::Const
				.contains(&Value.as_str())
		},

		Err(_) => false,
	}
}
