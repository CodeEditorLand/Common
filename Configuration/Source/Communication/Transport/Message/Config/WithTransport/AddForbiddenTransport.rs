//! # Transport::Config::AddForbiddenTransport: Struct method

impl MessageConfiguration {
	/// Adds a forbidden transport type.
	pub fn AddForbiddenTransport(
		mut self,

		TransportKind: Type::TransportMessageEnum,
	) -> Self {
		self.ForbiddenTransports.push(TransportKind);

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;
use super::super::MessageConfiguration;
