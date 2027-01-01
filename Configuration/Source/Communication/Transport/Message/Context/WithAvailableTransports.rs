//! # Transport::Context::WithAvailableTransports: Struct method

impl MessageContextRow {

	/// Sets custom available transports (for testing or override).
	pub fn WithAvailableTransports(
		mut self,

		Transports:Vec<Type::TransportMessageEnum>,
	) -> Self {
		self.AvailableTransports = Transports.into_iter().collect();

		self
	}
}

use crate::Transport::{
	Environment::{Constraints, Info, Requirement},
	Type,
};

use super::MessageContextRow;
