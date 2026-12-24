//! # Transport::Selector::Admission::Test::CrossNetworkExcludesIPC: cross-network requirement excludes local-only IPC

use super::super::Decide::Fn as Decide;
use super::super::Enum;
use super::Support::Native;
use crate::Transport::{
	Environment::{Constraints, Requirement},
	Type,
};

/// Cross-network requirement excludes local-only IPC.
#[test]
fn Fn() {
	let mut Requirement = Requirement::Struct::default();

	Requirement.CrossNetwork = true;

	let Context = Native::Fn(
		Requirement,
		Constraints::Struct::default(),
		vec![Type::Enum::IPC, Type::Enum::gRPC],
	);

	assert!(matches!(Decide(Type::Enum::IPC, &Context), Enum::Refused(_)));

	assert_eq!(Decide(Type::Enum::gRPC, &Context), Enum::Eligible);
}
