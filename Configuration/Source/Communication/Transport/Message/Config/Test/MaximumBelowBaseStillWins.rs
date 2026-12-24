//! # Transport::Config::Test::MaximumBelowBaseStillWins: a maximum below the base delay is still the ceiling

use std::time::Duration;

use super::super::Struct;

/// A maximum below the base delay is still the ceiling: the delay is
/// clamped before any jitter is applied.
#[test]
fn Fn() {
	assert_eq!(
		Struct::default()
			.WithRetryBaseDelay(Duration::from_secs(30))
			.WithRetryMaximumDelay(Duration::from_secs(2))
			.WithRetryJitter(false)
			.EffectiveRetryDelay(0),
		Duration::from_secs(2)
	);
}
