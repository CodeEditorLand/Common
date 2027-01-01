//! # Transport::Context::Requirement: Struct method

impl MessageContextRow {
	/// Gets the transport requirements.
	pub fn Requirement(&self) -> &Requirement::EnvironmentRequirement {
		&self.RequirementInfo
	}
}

use crate::Transport::{
	Environment::{Constraints, Info, Requirement},
	Type,
};
use super::MessageContextRow;
