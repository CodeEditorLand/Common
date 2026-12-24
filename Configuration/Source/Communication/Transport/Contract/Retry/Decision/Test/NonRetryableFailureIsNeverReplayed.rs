//! # Transport::Retry::Decision::Test::NonRetryableFailureIsNeverReplayed: a non-retryable failure class is refused before effect is considered

/// A non-retryable failure class is refused before effect is considered.
#[test]
fn Fn() {
	for Effect in [Effect::Enum::ReadOnly, Effect::Enum::Mutating] {
		assert_eq!(
			Decide(Effect, Commit::Enum::NotStarted, false),
			Enum::DoNotRetry
		);
	}
}

use super::super::Decide::Fn as Decide;
use super::super::{Commit, Effect, Enum};
