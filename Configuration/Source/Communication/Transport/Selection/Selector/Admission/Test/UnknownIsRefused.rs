//! # Transport::Selector::Admission::Test::UnknownIsRefused: an unknown transport kind is refused

/// An unknown transport kind is refused.
#[test]
fn Fn() {
	let Context = Native::Fn(
		Requirement::EnvironmentRequirement::default(),
		Constraints::EnvironmentConstraints::default(),
		vec![Type::TransportMessageEnum::IPC],
	);

	assert!(matches!(
		Decide(Type::TransportMessageEnum::Unknown, &Context),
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
