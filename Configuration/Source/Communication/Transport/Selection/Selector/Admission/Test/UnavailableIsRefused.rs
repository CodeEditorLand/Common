//! # Transport::Selector::Admission::Test::UnavailableIsRefused: a transport absent from the context's available set is refused

/// A transport absent from the context's available set is refused.
#[test]
fn Fn() {
	let Context = Native::Fn(
		Requirement::EnvironmentRequirement::default(),
		Constraints::EnvironmentConstraints::default(),
		vec![Type::TransportMessageEnum::gRPC],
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
