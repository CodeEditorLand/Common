//! # Transport::Config::IsAllowed: Struct method

impl MessageConfiguration {

	/// Checks if a transport type is allowed by this configuration.
	pub fn IsAllowed(&self, TransportKind:Type::TransportMessageEnum) -> bool {
		if self.ForbiddenTransports.contains(&TransportKind) {
			return false;
		}

		if self.AllowedTransports.is_empty() {
			true
		} else {
			self.AllowedTransports.contains(&TransportKind)
		}
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
