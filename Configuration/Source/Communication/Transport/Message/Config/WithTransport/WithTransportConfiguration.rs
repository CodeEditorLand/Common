//! # Transport::Config::WithTransportConfiguration: Struct method

impl MessageConfiguration {
	/// Adds a transport-specific configuration override.
	pub fn WithTransportConfiguration(
		mut self,

		TransportKind: Type::TransportMessageEnum,

		Configuration: serde_json::Value,
	) -> Self {
		self.TransportConfigurations.insert(TransportKind, Configuration);

		self
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;
use super::super::MessageConfiguration;
