//! # Transport::Config::AddForbiddenTransport: Struct method

impl Struct {

	/// Adds a forbidden transport type.
	pub fn AddForbiddenTransport(mut self, TransportKind:Type::Enum) -> Self {
		self.ForbiddenTransports.push(TransportKind);

		self
	}
}

use std::{collections::HashMap, time::Duration};

use serde::{Deserialize, Serialize};

use crate::Transport::Type;

use super::super::Struct;
