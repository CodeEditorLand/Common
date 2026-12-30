//! # Transport::Context::IsAllowed: Struct method

impl Struct {

	/// Checks if a transport type is allowed by constraints.
	pub fn IsAllowed(&self, TransportKind:Type::Enum) -> bool {
		if self.ConstraintsInfo.ForbiddenTransports.contains(&TransportKind) {
			return false;
		}

		if self.ConstraintsInfo.AllowedTransports.is_empty() {
			true
		} else {
			self.ConstraintsInfo.AllowedTransports.contains(&TransportKind)
		}
	}
}

use std::collections::HashSet;

use crate::Transport::{
	Environment::{Constraints, Info, Requirement},
	Type,
};

use super::Struct;
