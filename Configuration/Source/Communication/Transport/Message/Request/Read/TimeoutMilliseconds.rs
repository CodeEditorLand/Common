//! # Transport::Request::TimeoutMilliseconds: Struct method

impl MessageRequestRow {

	/// Gets the timeout from metadata, if present.
	pub fn TimeoutMilliseconds(&self) -> Option<u64> {
		C!(Meta_Option(self.Metadata, "timeout_ms"))
	}
}

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Timestamp, Type};

use super::super::MessageRequestRow;
