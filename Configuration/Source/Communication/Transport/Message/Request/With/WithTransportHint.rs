//! # Transport::Request::WithTransportHint: Struct method

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::Transport::{Correlation, Timestamp, Type};

use super::super::Struct;

impl Struct {
	/// Sets the preferred transport type.
	pub fn WithTransportHint(mut self, TransportKind:Type::Enum) -> Self {
	self.TransportHint = Some(TransportKind);

	self
	}
}
