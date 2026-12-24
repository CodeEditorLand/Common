//! # Transport::Response::WithMetadata: Struct method

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use crate::Transport::{Correlation, Strategy, Timestamp};

use super::super::{Error, Struct};

impl Struct {
	/// Adds metadata to the response.
	pub fn WithMetadata(
	mut self,

	Key:impl Into<String>,

	Value:impl Into<String>,
	) -> Self {
	self.Metadata.insert(Key.into(), Value.into());

	self
	}
}
