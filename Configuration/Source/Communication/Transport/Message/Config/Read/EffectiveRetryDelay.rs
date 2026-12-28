//! # Transport::Config::EffectiveRetryDelay: Struct method

impl Struct {

	/// Gets the effective retry delay for a given attempt number, considering
	/// jitter.
	///
	/// The configured maximum is a hard ceiling: jitter may shorten a delay,
	/// never push it past the cap. The doubling and its saturation are owned
	/// by `Hosted::Backoff::Exponential`; jitter and the post-jitter cap stay
	/// local because they are transport policy.
	pub fn EffectiveRetryDelay(&self, Attempt:u32) -> Duration {
		let mut Delay = Hosted::Backoff::Exponential::Fn(
			Attempt,

			self.RetryBaseDelay,

			self.RetryMaximumDelay,
		);

		if self.RetryJitterEnabled {
			let Nanoseconds = std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|Duration| Duration.subsec_nanos())
				.unwrap_or(0);

			let JitterAmount = Delay.as_millis() as f64 * 0.25;

			let AdjustedMilliseconds = (Delay.as_millis() as f64
				+ ((Nanoseconds % 1000) as f64 / 500.0 - 1.0) * JitterAmount)
				.max(1.0) as u64;

			Delay = Duration::from_millis(AdjustedMilliseconds);
		}

		// Apply the cap after jitter as well: a positive jitter term must not
		// turn a bounded backoff into an unbounded one.
		if Delay > self.RetryMaximumDelay {
			Delay = self.RetryMaximumDelay;
		}

		Delay
	}
}

use std::{collections::HashMap, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::Struct;
