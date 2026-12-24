//! # Transport::Retry::Decision::Test::AnUnknownEffectIsUnresolved: an undeclared effect is unresolved for every commit state

use super::super::Decide::Fn as Decide;
use super::super::{Commit, Effect, Enum};

/// An undeclared effect is unresolved for every commit state.
#[test]
fn Fn() {
	for Commit in [
		Commit::Enum::NotStarted,
		Commit::Enum::Committed,
		Commit::Enum::Unknown,
	] {
		assert_eq!(
			Decide(Effect::Enum::Unknown, Commit, true),
			Enum::Unresolved
		);
	}
}
