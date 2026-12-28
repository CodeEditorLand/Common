//! # Transport::Retry::Decision::Test::AReadIsReplayable: a read has no commit to duplicate

/// A read has no commit to duplicate, so it retries whatever the commit
/// state.
#[test]
fn Fn() {

	assert_eq!(
		Decide(Effect::Enum::ReadOnly, Commit::Enum::Unknown, true),

		Enum::Retry
	);
}

use super::super::{Commit, Decide::Fn as Decide, Effect, Enum};
