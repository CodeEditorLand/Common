//! # Transport::Selector::Admission::Test::LatencyPreferenceDoesNotRefuse: a latency bound is a preference, not an admission rule

/// A latency bound is a preference, not an admission rule: a static
/// estimate cannot prove a deadline.
#[test]
fn Fn() {
	let mut Requirement = Requirement::Struct::default();

	Requirement.MaximumLatencyMilliseconds = Some(1);

	let Context = Native::Fn(
		Requirement,
		Constraints::Struct::default(),
		vec![Type::Enum::IPC, Type::Enum::gRPC],
	);

	assert_eq!(Decide(Type::Enum::IPC, &Context), Enum::Eligible);

	assert_eq!(Decide(Type::Enum::gRPC, &Context), Enum::Eligible);
}

use super::super::Decide::Fn as Decide;
use super::super::Enum;
use super::Support::Native;
use crate::Transport::{
	Environment::{Constraints, Requirement},
	Type,
};
