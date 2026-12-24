//! # Transport::Config::WithTransportConfiguration: Struct method

use std::{collections::HashMap, time::Duration};
use serde::{Deserialize, Serialize};
use crate::Transport::Type;

use super::super::Struct;

impl Struct {
	/// Adds a transport-specific configuration override.
	pub fn WithTransportConfiguration(
	mut self,

	TransportKind:Type::Enum,

	Configuration:serde_json::Value,
	) -> Self {
	self.TransportConfigurations.insert(TransportKind, Configuration);

	self
	}
}
