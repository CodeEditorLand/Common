//! # Transport::Config::Test::TestEffectiveTimeout: a request timeout overrides the default

/// A request timeout overrides the default; `None` falls back to the
/// default.
#[test]
fn Fn() {

	let Configuration =
		MessageConfiguration::default().WithDefaultTimeout(Duration::from_secs(30));

	assert_eq!(Configuration.EffectiveTimeout(None), Duration::from_secs(30));

	assert_eq!(
		Configuration.EffectiveTimeout(Some(5000)),

		Duration::from_millis(5000)
	);
}

use std::time::Duration;

use super::super::MessageConfiguration;
