//! # Transport::Context::Detect: Struct method

impl MessageContextRow {

	/// Detects the current environment and creates a context with default
	/// requirements.
	pub fn Detect() -> Self {
		Self::New(
			Type::Default::TypeDefault::DetectEnvironment(),

			Requirement::EnvironmentRequirement::default(),

			Constraints::EnvironmentConstraints::default(),
		)
	}
}

use crate::Transport::{
	Environment::{Constraints, Info, Requirement},
	Type,
};

use super::MessageContextRow;
