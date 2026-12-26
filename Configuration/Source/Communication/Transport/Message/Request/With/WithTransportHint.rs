//! # Transport::Request::WithTransportHint: Struct method

impl Struct {

	/// Sets the preferred transport type.
	pub fn WithTransportHint(mut self, TransportKind:Type::Enum) -> Self {
		self.TransportHint = Some(TransportKind);

		self
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};

use super::super::Struct;
