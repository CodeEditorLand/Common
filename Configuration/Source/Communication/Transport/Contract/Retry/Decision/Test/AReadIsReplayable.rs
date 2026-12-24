//! # Transport::Retry::Decision::Test::AReadIsReplayable: a read has no commit to duplicate

use super::super::Decide::Fn as Decide;
use super::super::{Commit, Effect, Enum};

/// A read has no commit to duplicate, so it retries whatever the commit
/// state.
#[test]
fn Fn() {
	assert_eq!(
		Decide(Effect::Enum::ReadOnly, Commit::Enum::Unknown, true),
		Enum::Retry
	);
}
