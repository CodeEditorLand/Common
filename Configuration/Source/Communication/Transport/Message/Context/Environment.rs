//! # Transport::Context::Environment: Struct method

impl MessageContextRow {
	/// Gets the environment information.
	pub fn Environment(&self) -> &Info::EnvironmentInfo {
		&self.EnvironmentInfo
	}
}

use crate::Transport::{
	Environment::{Constraints, Info, Requirement},
	Type,
};
use super::MessageContextRow;
