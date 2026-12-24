//! # Transport::Context::IsAllowed: Struct method

use std::collections::HashSet;
use crate::Transport::{
	Environment::Constraints, Environment::Info, Environment::Requirement, Type,
};

use super::Struct;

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
