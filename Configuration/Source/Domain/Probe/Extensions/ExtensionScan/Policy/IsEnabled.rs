//! # Probe::ExtensionScan::Policy::IsEnabled: Whether the switch environment key `Key` is set to an enabled value

/// Whether the switch environment key `Key` is set to an enabled value.
pub fn Fn(Key: &str) -> bool {
	match Hosted::Environment::Read::String(Key) {
		Some(Value) => {
			super::super::Environment::EnabledValues::Const
				.contains(&Value.as_str())
		},

		None => false,
	}
}
