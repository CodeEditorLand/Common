//! # Transport::Retry::Decision::Test::NonRetryableFailureIsNeverReplayed: a non-retryable failure class is refused before effect is considered

/// A non-retryable failure class is refused before effect is considered.
#[test]
fn Fn() {
	for Effect in [
		Effect::DecisionEffectEnum::ReadOnly,
		Effect::DecisionEffectEnum::Mutating,
	] {
		assert_eq!(
			Decide(Effect, Commit::DecisionCommit::NotStarted, false),
			RetryDecisionEnum::DoNotRetry
		);
	}
}

use super::super::{Commit, Decide::Fn as Decide, Effect, RetryDecisionEnum};
