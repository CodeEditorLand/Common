//! # Transport::Request::WithMetadata: Struct method

impl Struct {

	/// Adds a metadata key-value pair.
	pub fn WithMetadata(
		mut self,

		Key:impl Into<String>,

		Value:impl Into<String>,
	) -> Self {
		self.Metadata.insert(Key.into(), Value.into());

		self
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};

use super::super::Struct;
