//! # Transport::Context::TransportAvailable: Struct method

impl MessageContextRow {
	/// Checks if a transport type is available in this environment.
	pub fn TransportAvailable(
		&self,

		TransportKind: Type::TransportMessageEnum,
	) -> bool {
		self.AvailableTransports.contains(&TransportKind)
	}
}

use crate::Transport::{
	Environment::{Constraints, Info, Requirement},
	Type,
};
use super::MessageContextRow;
