//! # Transport::Config::AddForbiddenTransport: Struct method

use std::{collections::HashMap, time::Duration};
use serde::{Deserialize, Serialize};
use crate::Transport::Type;

use super::super::Struct;

impl Struct {
	/// Adds a forbidden transport type.
	pub fn AddForbiddenTransport(mut self, TransportKind:Type::Enum) -> Self {
	self.ForbiddenTransports.push(TransportKind);

	self
	}
}
