//! # Transport::Context::New: Struct method

impl Struct {
	/// Creates a new transport selection context.
	pub fn New(
	EnvironmentInfo:Info::Struct,

	RequirementInfo:Requirement::Struct,

	ConstraintsInfo:Constraints::Struct,
	) -> Self {
	Self {
		AvailableTransports:Type::Default::Struct::ListAvailable()
			.into_iter()
			.collect(),

		ConstraintsInfo,

		EnvironmentInfo,

		RequirementInfo,
	}
	}
}

use std::collections::HashSet;
use crate::Transport::{
	Environment::Constraints, Environment::Info, Environment::Requirement, Type,
};

use super::Struct;
