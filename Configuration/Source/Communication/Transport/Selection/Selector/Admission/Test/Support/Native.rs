//! # Transport::Selector::Admission::Test::Support::Native: one native context with the given requirements and available kinds

/// One native context with the given requirements and available kinds.
pub(crate) fn Fn(
	Requirement:Requirement::Struct,

	Constraints:Constraints::Struct,

	Available:Vec<Type::Enum>,
) -> Context::Struct {

	Context::Struct::New(
		Info::Struct::New(Platform::Enum::MacOS, false, true, None),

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
