//! # Transport::Retry::Decision::Test::ACommittedMutationIsNotReplayed: a write that committed and lost its reply must not be applied again

/// The witness case: a write that committed and then lost its reply must
/// not be applied again.
#[test]
fn Fn() {
	assert_eq!(
		Decide(Effect::Enum::Mutating, Commit::Enum::Committed, true),
		Enum::DoNotRetry
	);
}

use super::super::Decide::Fn as Decide;
use super::super::{Commit, Effect, Enum};
