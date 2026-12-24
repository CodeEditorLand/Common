//! # Transport::Selector::Admission::Test::CrossProcessExcludesWASM: cross-process requirement excludes in-realm WASM

use super::super::Decide::Fn as Decide;
use super::super::Enum;
use crate::Transport::{
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Type,
};

/// Cross-process requirement excludes in-realm WASM.
#[test]
fn Fn() {
	let mut Requirement = Requirement::Struct::default();

	Requirement.CrossProcess = true;

	let Context = Context::Struct::New(
		Info::Struct::New(Platform::Enum::Browser, true, false, None),
		Requirement,
		Constraints::Struct::default(),
	)
	.WithAvailableTransports(vec![Type::Enum::WASM, Type::Enum::gRPC]);

	assert!(matches!(Decide(Type::Enum::WASM, &Context), Enum::Refused(_)));

	assert_eq!(Decide(Type::Enum::gRPC, &Context), Enum::Eligible);
}
