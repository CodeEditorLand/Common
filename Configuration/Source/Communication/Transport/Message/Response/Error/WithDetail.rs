//! # Transport::Response::Error::WithDetail: Struct method

impl Struct {

	/// Adds a detail key-value pair to the error.
	pub fn WithDetail(
		mut self,

		Key:impl Into<String>,

		Value:impl Into<String>,
	) -> Self {
		self.Details.insert(Key.into(), Value.into());

		self
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::Strategy::Code;

use super::Struct;
