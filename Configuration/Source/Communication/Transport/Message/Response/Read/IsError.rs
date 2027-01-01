//! # Transport::Response::IsError: Struct method

impl MessageResponseRow {

	/// Checks if this response is an error.
	pub fn IsError(&self) -> bool { !self.Success }
}

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Strategy, Timestamp};

use super::super::{Error, MessageResponseRow};
