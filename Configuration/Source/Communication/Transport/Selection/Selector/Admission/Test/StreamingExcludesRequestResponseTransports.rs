//! # Transport::Selector::Admission::Test::StreamingExcludesRequestResponseTransports: a required feature cannot be traded against a score

/// The witness case: a required feature cannot be traded against a
/// score.
#[test]
fn Fn() {
	let mut Requirement = Requirement::Struct::default();

	Requirement.StreamingRequired = true;

	let Context = Native::Fn(
		Requirement,
		Constraints::Struct::default(),
		vec![Type::Enum::IPC, Type::Enum::gRPC],
	);

	assert!(matches!(Decide(Type::Enum::IPC, &Context), Enum::Refused(_)));

	assert_eq!(Decide(Type::Enum::gRPC, &Context), Enum::Eligible);
}

use super::super::Decide::Fn as Decide;
use super::super::Enum;
use super::Support::Native;
use crate::Transport::{
	Environment::{Constraints, Requirement},
	Type,
};
