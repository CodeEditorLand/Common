//! # Transport::Response::ErrorCode: Struct method

impl Struct {

	/// Gets the error code if this is an error response.
	pub fn ErrorCode(&self) -> Option<Strategy::Code::Enum> {
		self.Error.as_ref().map(|ErrorInfo| ErrorInfo.Code)
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::{Correlation, Strategy, Timestamp};

use super::super::{Error, Struct};
