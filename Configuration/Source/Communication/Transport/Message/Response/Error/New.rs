//! # Transport::Response::Error::New: Struct method

impl ResponseErrorRow {
	/// Creates a new error with the given code and message.
	pub fn New(
		Code: Code::StrategyCodeEnum,

		Message: impl Into<String>,
	) -> Self {
		Self { Code, Details: BBTreeMap::new(), Message: Message.into() }
	}
}

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

use crate::Transport::Strategy::Code;
use super::ResponseErrorRow;
