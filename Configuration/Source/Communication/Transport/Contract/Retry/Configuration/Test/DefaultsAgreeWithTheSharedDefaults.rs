//! # Transport::Retry::Configuration::Test::DefaultsAgreeWithTheSharedDefaults: Default agrees with the shared configuration defaults

/// The projected defaults equal `Struct::default` for every field.
#[test]
fn Fn() {

	let Shared = Config::Struct::default();

	let View = Struct::from(&Shared);

	let Fallback = Struct::default();

	assert_eq!(View.MaximumAttempts, Fallback.MaximumAttempts);

	assert_eq!(View.BaseDelay, Fallback.BaseDelay);

	assert_eq!(View.MaximumDelay, Fallback.MaximumDelay);

	assert_eq!(View.JitterEnabled, Fallback.JitterEnabled);
}

use super::super::Struct;

use crate::Transport::Config;
