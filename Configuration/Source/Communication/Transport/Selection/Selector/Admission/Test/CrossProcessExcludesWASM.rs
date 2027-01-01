//! # Transport::Selector::Admission::Test::CrossProcessExcludesWASM: cross-process requirement excludes in-realm WASM

/// Cross-process requirement excludes in-realm WASM.
#[test]
fn Fn() {
	let mut Requirement = Requirement::EnvironmentRequirement::default();

	Requirement.CrossProcess = true;

	let Context = Context::MessageContextRow::New(
		Info::EnvironmentInfo::New(
			Platform::EnvironmentPlatformEnum::Browser,
			true,
			false,
			None,
		),
		Requirement,
		Constraints::EnvironmentConstraints::default(),
	)
	.WithAvailableTransports(vec![
		Type::TransportMessageEnum::WASM,
		Type::TransportMessageEnum::gRPC,
	]);

	assert!(matches!(
		Decide(Type::TransportMessageEnum::WASM, &Context),
		SelectorAdmission::Refused(_)
	));

	assert_eq!(
		Decide(Type::TransportMessageEnum::gRPC, &Context),
		SelectorAdmission::Eligible
	);
}

use super::super::{Decide::Fn as Decide, SelectorAdmission};
use crate::Transport::{
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Type,
};
