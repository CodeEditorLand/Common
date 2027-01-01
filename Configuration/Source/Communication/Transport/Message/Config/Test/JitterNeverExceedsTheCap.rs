//! # Transport::Config::Test::JitterNeverExceedsTheCap: jitter never lifts the result above the configured ceiling

/// Jitter is a fraction of the delay and never lifts the result above the
/// configured ceiling.
#[test]
fn Fn() {

	let Maximum = Duration::from_secs(10);

	let Configuration = MessageConfiguration::default()
		.WithRetryBaseDelay(Maximum)
		.WithRetryMaximumDelay(Maximum)
		.WithRetryJitter(true);

	for Attempt in [0, 1, 4, 10, 30] {
		for _ in 0..64 {
			let Delay = Configuration.EffectiveRetryDelay(Attempt);

			assert!(
				Delay <= Maximum,

				"attempt {Attempt} produced {Delay:?} above the \
				 {Maximum:?} cap"
			);

			assert!(
				!Delay.is_zero(),

				"attempt {Attempt} produced a zero delay"
			);
		}
	}
}

use std::time::Duration;

use super::super::MessageConfiguration;
