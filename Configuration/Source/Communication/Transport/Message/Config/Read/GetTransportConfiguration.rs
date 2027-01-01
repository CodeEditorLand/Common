//! # Transport::Config::GetTransportConfiguration: Struct method

impl MessageConfiguration {

	/// Gets the transport-specific configuration for the given type, if any.
	pub fn GetTransportConfiguration(
		&self,

		TransportKind:Type::TransportMessageEnum,
	) -> Option<&serde_json::Value> {
		self.TransportConfigurations.get(&TransportKind)
	}
}

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::MessageConfiguration;
