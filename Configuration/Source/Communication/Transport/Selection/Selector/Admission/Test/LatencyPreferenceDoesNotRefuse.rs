//! # Transport::Selector::Admission::Test::LatencyPreferenceDoesNotRefuse: a latency bound is a preference, not an admission rule

/// A latency bound is a preference, not an admission rule: a static
/// estimate cannot prove a deadline.
#[test]
fn Fn() {
	let mut Requirement = Requirement::EnvironmentRequirement::default();

	Requirement.MaximumLatencyMilliseconds = Some(1);

	let Context = Native::Fn(
		Requirement,
		Constraints::EnvironmentConstraints::default(),
		vec![Type::TransportMessageEnum::IPC, Type::TransportMessageEnum::gRPC],
	);

	assert_eq!(
		Decide(Type::TransportMessageEnum::IPC, &Context),
		SelectorAdmission::Eligible
	);

	assert_eq!(
		Decide(Type::TransportMessageEnum::gRPC, &Context),
		SelectorAdmission::Eligible
	);
}

use super::{
	super::{Decide::Fn as Decide, SelectorAdmission},
	Support::Native,
};
use crate::Transport::{
	Environment::{Constraints, Requirement},
	Type,
};
