//! # Transport::Manifest::Entry::Policy::Reconnect::ImplDefault: Default is no reconnect policy

impl Default for super::PolicyReconnect {
	fn default() -> Self {
		Self { Enabled: false, MaxAttempts: 0, DelayMilliseconds: 0 }
	}
}
