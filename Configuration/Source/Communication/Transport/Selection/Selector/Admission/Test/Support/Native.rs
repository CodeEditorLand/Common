//! # Transport::Selector::Admission::Test::Support::Native: one native context with the given requirements and available kinds

/// One native context with the given requirements and available kinds.
pub(crate) fn Fn(
	Requirement: Requirement::EnvironmentRequirement,

	Constraints: Constraints::EnvironmentConstraints,

	Available: Vec<Type::TransportMessageEnum>,
) -> Context::MessageContextRow {
	Context::MessageContextRow::New(
		Info::EnvironmentInfo::New(
			Platform::EnvironmentPlatformEnum::MacOS,
			false,
			true,
			None,
		),
		Requirement,
		Constraints,
	)
	.WithAvailableTransports(Available)
}

use crate::Transport::{
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Type,
};
