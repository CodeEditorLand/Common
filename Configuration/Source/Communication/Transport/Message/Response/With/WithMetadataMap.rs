//! # Transport::Response::WithMetadataMap: Struct method

impl MessageResponseRow {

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

use crate::Transport::{Correlation, Strategy, Timestamp};

use super::super::{Error, MessageResponseRow};
