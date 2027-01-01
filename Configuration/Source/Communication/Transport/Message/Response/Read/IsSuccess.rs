//! # Transport::Response::IsSuccess: Struct method

impl MessageResponseRow {

	/// Checks if this response is a success.
	pub fn IsSuccess(&self) -> bool { self.Success }
}

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Strategy, Timestamp};

use super::super::{Error, MessageResponseRow};
