//! # Transport::Config::WithAllowedTransports: Struct method

impl MessageConfiguration {
	/// Sets the allowed transport types for auto-selection.
	pub fn WithAllowedTransports(
		mut self,

		Transports: Vec<Type::TransportMessageEnum>,
	) -> Self {
		self.AllowedTransports = Transports;

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;
use super::super::MessageConfiguration;
