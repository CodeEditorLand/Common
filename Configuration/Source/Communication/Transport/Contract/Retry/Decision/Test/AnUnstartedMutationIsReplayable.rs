//! # Transport::Retry::Decision::Test::AnUnstartedMutationIsReplayable: a mutation that never reached the resource can be replayed safely

/// A mutation that never reached the resource can be replayed safely.
#[test]
fn Fn() {
	assert_eq!(
		Decide(
			Effect::DecisionEffectEnum::Mutating,
			Commit::DecisionCommit::NotStarted,
			true
		),
		RetryDecisionEnum::Retry
	);
}

use super::super::{Commit, Decide::Fn as Decide, Effect, RetryDecisionEnum};
