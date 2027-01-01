//! # Transport::Selector::Admission::Test::StreamingExcludesRequestResponseTransports: a required feature cannot be traded against a score

/// The witness case: a required feature cannot be traded against a
/// score.
#[test]
fn Fn() {
	let mut Requirement = Requirement::EnvironmentRequirement::default();

	Requirement.StreamingRequired = true;

	let Context = Native::Fn(
		Requirement,
		Constraints::EnvironmentConstraints::default(),
		vec![Type::TransportMessageEnum::IPC, Type::TransportMessageEnum::gRPC],
	);

	assert!(matches!(
		Decide(Type::TransportMessageEnum::IPC, &Context),
		SelectorAdmission::Refused(_)
	));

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
