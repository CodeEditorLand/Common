//! # Transport::Request::WithPayload: Struct method

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::Transport::{Correlation, Timestamp, Type};

use super::super::Struct;

impl Struct {
	/// Sets the binary payload.
	pub fn WithPayload(mut self, Payload:Vec<u8>) -> Self {
	self.Payload = Payload;

	self
	}
}
