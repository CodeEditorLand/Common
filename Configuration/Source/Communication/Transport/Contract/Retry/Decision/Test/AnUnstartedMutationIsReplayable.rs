//! # Transport::Retry::Decision::Test::AnUnstartedMutationIsReplayable: a mutation that never reached the resource can be replayed safely

/// A mutation that never reached the resource can be replayed safely.
#[test]
fn Fn() {

	assert_eq!(
		Decide(Effect::Enum::Mutating, Commit::Enum::NotStarted, true),

		Enum::Retry
	);
}

use super::super::{Commit, Decide::Fn as Decide, Effect, Enum};
