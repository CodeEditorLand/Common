//! # Transport::Context::WithAvailableTransports: Struct method

impl Struct {
	/// Sets custom available transports (for testing or override).
	pub fn WithAvailableTransports(
	mut self,

	Transports:Vec<Type::Enum>,
	) -> Self {
	self.AvailableTransports = Transports.into_iter().collect();

	self
	}
}

use std::collections::HashSet;
use crate::Transport::{
	Environment::Constraints, Environment::Info, Environment::Requirement, Type,
};

use super::Struct;
