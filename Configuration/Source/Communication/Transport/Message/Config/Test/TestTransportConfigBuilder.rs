//! # Transport::Config::Test::TestTransportConfigBuilder: the builder overrides timeout, retry count and jitter

/// The builder overrides timeout, retry count and jitter on the returned
/// value.
#[test]
fn Fn() {

	let Configuration = MessageConfiguration::default()
		.WithDefaultTimeout(Duration::from_secs(60))
		.WithMaximumRetries(5)
		.WithRetryJitter(false);

	assert_eq!(Configuration.DefaultTimeout, Duration::from_secs(60));

	assert_eq!(Configuration.MaximumRetries, 5);

	assert!(!Configuration.RetryJitterEnabled);
}

use std::time::Duration;

use super::super::MessageConfiguration;
