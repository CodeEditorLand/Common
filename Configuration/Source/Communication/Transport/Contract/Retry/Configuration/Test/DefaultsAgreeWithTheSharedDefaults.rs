//! # Transport::Retry::Configuration::Test::DefaultsAgreeWithTheSharedDefaults: Default agrees with the shared configuration defaults

/// The projected defaults equal `Struct::default` for every field.
#[test]
fn Fn() {

	let Shared = Config::MessageConfiguration::default();

	let View = RetryConfigurationRow::from(&Shared);

	let Fallback = RetryConfigurationRow::default();

	assert_eq!(View.MaximumAttempts, Fallback.MaximumAttempts);

	assert_eq!(View.BaseDelay, Fallback.BaseDelay);

	assert_eq!(View.MaximumDelay, Fallback.MaximumDelay);

	assert_eq!(View.JitterEnabled, Fallback.JitterEnabled);
}

use super::super::RetryConfigurationRow;

use crate::Transport::Config;
