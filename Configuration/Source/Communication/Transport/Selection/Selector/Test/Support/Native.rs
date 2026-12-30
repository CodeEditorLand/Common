//! # Transport::Selector::Test::Support::Native: a native context with IPC and gRPC available

/// A native context with IPC and gRPC available.
pub(crate) fn Fn(Requirement:Requirement::Struct) -> Context::Struct {

	Context::Struct::New(
		Info::Struct::New(Platform::Enum::MacOS, false, true, None),

		Requirement,

		Constraints::Struct::default(),
	)
	.WithAvailableTransports(vec![Type::Enum::IPC, Type::Enum::gRPC])
}

use crate::Transport::{
	Context,
	Environment::{Constraints, Info, Platform, Requirement},
	Type,
};
