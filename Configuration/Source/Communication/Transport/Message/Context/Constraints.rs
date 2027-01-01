//! # Transport::Context::Constraints: Struct method

impl MessageContextRow {
	/// Gets the transport constraints.
	pub fn Constraints(&self) -> &Constraints::EnvironmentConstraints {
		&self.ConstraintsInfo
	}
}

use crate::Transport::{
	Environment::{Constraints, Info, Requirement},
	Type,
};
use super::MessageContextRow;
