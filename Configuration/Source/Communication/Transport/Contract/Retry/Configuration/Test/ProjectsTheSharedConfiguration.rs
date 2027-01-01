//! # Transport::Retry::Configuration::Test::ProjectsTheSharedConfiguration: the shared configuration is the authority

/// The shared configuration is the authority; this view must not restate a
/// different number.
#[test]
fn Fn() {

	let Shared = Config::MessageConfiguration::default()
		.WithMaximumRetries(7)
		.WithRetryBaseDelay(Duration::from_millis(250))
		.WithRetryMaximumDelay(Duration::from_secs(4))
		.WithRetryJitter(false);

	let View = RetryConfigurationRow::from(&Shared);

	assert_eq!(View.MaximumAttempts, 7);

	assert_eq!(View.BaseDelay, Duration::from_millis(250));

	assert_eq!(View.MaximumDelay, Duration::from_secs(4));

	assert!(!View.JitterEnabled);
}

use std::time::Duration;

use super::super::RetryConfigurationRow;

use crate::Transport::Config;
