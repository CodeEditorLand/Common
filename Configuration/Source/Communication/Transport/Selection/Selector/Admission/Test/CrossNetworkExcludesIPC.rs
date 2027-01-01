//! # Transport::Selector::Admission::Test::CrossNetworkExcludesIPC: cross-network requirement excludes local-only IPC

/// Cross-network requirement excludes local-only IPC.
#[test]
fn Fn() {
	let mut Requirement = Requirement::EnvironmentRequirement::default();

	Requirement.CrossNetwork = true;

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
