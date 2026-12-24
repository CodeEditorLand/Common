//! # Transport::Selector::Admission::Test::ForbiddenIsRefused: a transport forbidden by policy is refused

use super::super::Decide::Fn as Decide;
use super::super::Enum;
use super::Support::Native;
use crate::Transport::{
	Environment::{Constraints, Requirement},
	Type,
};

/// A transport forbidden by policy is refused.
#[test]
fn Fn() {
	let mut Constraints = Constraints::Struct::default();

	Constraints.ForbiddenTransports.push(Type::Enum::IPC);

	let Context = Native::Fn(
		Requirement::Struct::default(),
		Constraints,
		vec![Type::Enum::IPC, Type::Enum::gRPC],
	);

	assert!(matches!(Decide(Type::Enum::IPC, &Context), Enum::Refused(_)));
}
