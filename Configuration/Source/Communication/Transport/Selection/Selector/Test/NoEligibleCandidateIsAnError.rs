//! # Transport::Selector::Test::NoEligibleCandidateIsAnError: every candidate refused is an error, not a silent default

/// Every candidate refused is an error, not a silent default.
#[test]
fn Fn() {
	let mut Constraints = Constraints::EnvironmentConstraints::default();

	Constraints.ForbiddenTransports.extend([
		Type::TransportMessageEnum::IPC,
		Type::TransportMessageEnum::gRPC,
	]);

	assert!(
		SelectionSelectorRow::New()
			.SelectBest(
				&Context::MessageContextRow::New(
					Info::EnvironmentInfo::New(
						Platform::EnvironmentPlatformEnum::MacOS,
						false,
						true,
						None
					),
					Requirement::EnvironmentRequirement::default(),
					Constraints,
				)
				.WithAvailableTransports(vec![
					Type::TransportMessageEnum::IPC,
					Type::TransportMessageEnum::gRPC
				])
			)
			.is_err()
	);
}

use super::super::SelectionSelectorRow;
use crate::Transport::{
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Type,
};
