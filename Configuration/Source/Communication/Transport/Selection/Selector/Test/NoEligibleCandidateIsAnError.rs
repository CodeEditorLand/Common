//! # Transport::Selector::Test::NoEligibleCandidateIsAnError: every candidate refused is an error, not a silent default

use super::super::Struct;
use crate::Transport::{
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Type,
};

/// Every candidate refused is an error, not a silent default.
#[test]
fn Fn() {
	let mut Constraints = Constraints::Struct::default();

	Constraints
		.ForbiddenTransports
		.extend([Type::Enum::IPC, Type::Enum::gRPC]);

	assert!(
		Struct::New()
			.SelectBest(
				&Context::Struct::New(
					Info::Struct::New(
						Platform::Enum::MacOS,
						false,
						true,
						None
					),
					Requirement::Struct::default(),
					Constraints,
				)
				.WithAvailableTransports(vec![
					Type::Enum::IPC,
					Type::Enum::gRPC
				])
			)
			.is_err()
	);
}
