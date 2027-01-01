//! # Transport::Retry::Decision::Test::AnUnknownEffectIsUnresolved: an undeclared effect is unresolved for every commit state

/// An undeclared effect is unresolved for every commit state.
#[test]
fn Fn() {

	for Commit in [
		Commit::DecisionCommit::NotStarted,

		Commit::DecisionCommit::Committed,

		Commit::DecisionCommit::Unknown,
	] {
		assert_eq!(
			Decide(Effect::DecisionEffectEnum::Unknown, Commit, true),

			RetryDecisionEnum::Unresolved
		);
	}
}

use super::super::{Commit, Decide::Fn as Decide, Effect, RetryDecisionEnum};
