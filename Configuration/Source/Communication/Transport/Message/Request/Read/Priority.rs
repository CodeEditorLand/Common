//! # Transport::Request::Priority: Struct method

impl MessageRequestRow {

	/// Gets the priority from metadata, if present.
	pub fn Priority(&self) -> Option<u32> {
		C!(Meta_Option(self.Metadata, "priority"))
	}
}

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};

use super::super::MessageRequestRow;
