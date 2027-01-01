//! # Transport::Response::ErrorCode: Struct method

impl MessageResponseRow {

	/// Gets the error code if this is an error response.
	pub fn ErrorCode(&self) -> Option<Strategy::Code::StrategyCodeEnum> {
		self.Error.as_ref().map(|ErrorInfo| ErrorInfo.Code)
	}
}

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Strategy, Timestamp};

use super::super::{Error, MessageResponseRow};
