//! # Transport::Manifest::Entry::Policy::Reconnect::None: no reconnect policy

impl super::PolicyReconnect {

	/// No reconnect policy.
	pub fn None() -> Self { Self::default() }
}
