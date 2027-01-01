//! # Transport::Retry::Decision::Test::ACommittedMutationIsNotReplayed: a write that committed and lost its reply must not be applied again

/// The witness case: a write that committed and then lost its reply must
/// not be applied again.
#[test]
fn Fn() {
	assert_eq!(
		Decide(
			Effect::DecisionEffectEnum::Mutating,
			Commit::DecisionCommit::Committed,
			true
		),
		RetryDecisionEnum::DoNotRetry
	);
}

use super::super::{Commit, Decide::Fn as Decide, Effect, RetryDecisionEnum};
