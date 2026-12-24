//! # Transport::Context::TransportAvailable: Struct method

use std::collections::HashSet;
use crate::Transport::{
	Environment::Constraints, Environment::Info, Environment::Requirement, Type,
};

use super::Struct;

impl Struct {
	/// Checks if a transport type is available in this environment.
	pub fn TransportAvailable(&self, TransportKind:Type::Enum) -> bool {
	self.AvailableTransports.contains(&TransportKind)
	}
}
