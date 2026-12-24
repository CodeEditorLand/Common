//! # Transport::Retry::Decision::Test::AnUncertainMutationIsUnresolved: a timeout after an uncertain write is unresolved

/// A timeout after an uncertain write is unresolved, not retryable.
#[test]
fn Fn() {
	assert_eq!(
		Decide(Effect::Enum::Mutating, Commit::Enum::Unknown, true),
		Enum::Unresolved
	);
}

use super::super::Decide::Fn as Decide;
use super::super::{Commit, Effect, Enum};
