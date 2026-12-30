//! # Transport::Config::GetTransportConfiguration: Struct method

impl Struct {

	/// Gets the transport-specific configuration for the given type, if any.
	pub fn GetTransportConfiguration(
		&self,

		TransportKind:Type::Enum,
	) -> Option<&serde_json::Value> {
		self.TransportConfigurations.get(&TransportKind)
	}
}

use std::{collections::HashMap, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::Struct;
