//! # Transport::Config::Test::TestEffectiveTimeout: a request timeout overrides the default

use std::time::Duration;

use super::super::Struct;

/// A request timeout overrides the default; `None` falls back to the
/// default.
#[test]
fn Fn() {
	let Configuration =
		Struct::default().WithDefaultTimeout(Duration::from_secs(30));

	assert_eq!(
		Configuration.EffectiveTimeout(None),
		Duration::from_secs(30)
	);

	assert_eq!(
		Configuration.EffectiveTimeout(Some(5000)),
		Duration::from_millis(5000)
	);
}
