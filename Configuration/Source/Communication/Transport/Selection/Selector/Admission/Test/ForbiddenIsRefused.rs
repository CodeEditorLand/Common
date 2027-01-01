//! # Transport::Selector::Admission::Test::ForbiddenIsRefused: a transport forbidden by policy is refused

/// A transport forbidden by policy is refused.
#[test]
fn Fn() {
	let mut Constraints = Constraints::EnvironmentConstraints::default();

	Constraints.ForbiddenTransports.push(Type::TransportMessageEnum::IPC);

	let Context = Native::Fn(
		Requirement::EnvironmentRequirement::default(),
		Constraints,
		vec![Type::TransportMessageEnum::IPC, Type::TransportMessageEnum::gRPC],
	);

	assert!(matches!(
		Decide(Type::TransportMessageEnum::IPC, &Context),
		SelectorAdmission::Refused(_)
	));
}

use super::{
	super::{Decide::Fn as Decide, SelectorAdmission},
	Support::Native,
};
use crate::Transport::{
	Environment::{Constraints, Requirement},
	Type,
};
