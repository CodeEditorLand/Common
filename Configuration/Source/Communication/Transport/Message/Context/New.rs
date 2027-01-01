//! # Transport::Context::New: Struct method

impl MessageContextRow {
	/// Creates a new transport selection context.
	pub fn New(
		EnvironmentInfo: Info::EnvironmentInfo,

		RequirementInfo: Requirement::EnvironmentRequirement,

		ConstraintsInfo: Constraints::EnvironmentConstraints,
	) -> Self {
		Self {
			AvailableTransports: Type::Default::TypeDefault::ListAvailable()
				.into_iter()
				.collect(),

			ConstraintsInfo,

			EnvironmentInfo,

			RequirementInfo,
		}
	}
}

use crate::Transport::{
	Environment::{Constraints, Info, Requirement},
	Type,
};
use super::MessageContextRow;
