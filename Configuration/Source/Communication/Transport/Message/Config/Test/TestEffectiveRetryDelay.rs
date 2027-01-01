//! # Transport::Config::Test::TestEffectiveRetryDelay: without jitter the delay doubles per attempt and saturates

/// Without jitter the delay doubles per attempt and saturates at the
/// configured maximum.
#[test]
fn Fn() {

	let Configuration = MessageConfiguration::default()
		.WithRetryBaseDelay(Duration::from_millis(100))
		.WithRetryMaximumDelay(Duration::from_secs(10))
		.WithRetryJitter(false);

	assert_eq!(
		Configuration.EffectiveRetryDelay(0),

		Duration::from_millis(100)
	);

	assert_eq!(
		Configuration.EffectiveRetryDelay(1),

		Duration::from_millis(200)
	);

	assert_eq!(
		Configuration.EffectiveRetryDelay(2),

		Duration::from_millis(400)
	);

	assert_eq!(Configuration.EffectiveRetryDelay(10), Duration::from_secs(10));
}

use std::time::Duration;

use super::super::MessageConfiguration;
