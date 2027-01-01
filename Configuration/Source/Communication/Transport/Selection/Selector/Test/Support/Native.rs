//! # Transport::Selector::Test::Support::Native: a native context with IPC and gRPC available

/// A native context with IPC and gRPC available.
pub(crate) fn Fn(
	Requirement: Requirement::EnvironmentRequirement,
) -> Context::MessageContextRow {
	Context::MessageContextRow::New(
		Info::EnvironmentInfo::New(
			Platform::EnvironmentPlatformEnum::MacOS,
			false,
			true,
			None,
		),
		Requirement,
		Constraints::EnvironmentConstraints::default(),
	)
	.WithAvailableTransports(vec![
		Type::TransportMessageEnum::IPC,
		Type::TransportMessageEnum::gRPC,
	])
}

use crate::Transport::{
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Type,
};
