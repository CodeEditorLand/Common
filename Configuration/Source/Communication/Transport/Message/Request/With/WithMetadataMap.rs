//! # Transport::Request::WithMetadataMap: Struct method

impl Struct {
	/// Sets the entire metadata map.
	pub fn WithMetadataMap(
		mut self,
		Metadata:BBTreeMap<String, String>,
	) -> Self {
		self.Metadata = Metadata;

		self
	}
}

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};
use super::super::Struct;
