//! # Transport::Retry::Decision::Test::AnUncertainMutationIsUnresolved: a timeout after an uncertain write is unresolved

/// A timeout after an uncertain write is unresolved, not retryable.
#[test]
fn Fn() {
	assert_eq!(
		Decide(
			Effect::DecisionEffectEnum::Mutating,
			Commit::DecisionCommit::Unknown,
			true
		),
		RetryDecisionEnum::Unresolved
	);
}

use super::super::{Commit, Decide::Fn as Decide, Effect, RetryDecisionEnum};
