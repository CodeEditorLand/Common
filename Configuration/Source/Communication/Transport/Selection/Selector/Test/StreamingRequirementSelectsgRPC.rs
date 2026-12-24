//! # Transport::Selector::Test::StreamingRequirementSelectsgRPC: with streaming required, admission excludes IPC before scoring

/// With streaming required, admission excludes IPC before scoring, so the
/// only eligible candidate is gRPC.
#[test]
fn Fn() {
	let mut Requirement = Requirement::Struct::default();

	Requirement.StreamingRequired = true;

	assert_eq!(
		Struct::New()
			.SelectBest(&Native::Fn(Requirement))
			.expect("a candidate should be eligible"),
		"gRPC"
	);
}

use super::super::Struct;
use super::Support::Native;
use crate::Transport::Environment::Requirement;
