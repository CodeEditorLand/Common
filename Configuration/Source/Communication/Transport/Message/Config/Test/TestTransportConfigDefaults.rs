//! # Transport::Config::Test::TestTransportConfigDefaults: the defaults are a 30 s timeout, 3 retries and enabled health checks and metrics

/// The defaults are a 30 s timeout, 3 retries, health checks enabled and
/// metrics enabled.
#[test]
fn Fn() {

	let Configuration = MessageConfiguration::default();

	assert_eq!(Configuration.DefaultTimeout, Duration::from_secs(30));

	assert_eq!(Configuration.MaximumRetries, 3);

	assert!(Configuration.HealthChecksEnabled);

	assert!(Configuration.MetricsEnabled);
}

use std::time::Duration;

use super::super::MessageConfiguration;
