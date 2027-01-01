//! # Transport::Error::New: Struct method

impl MessageErrorRow {
	/// Creates a new transport error with the given code and message.
	pub fn New(
		Code: Code::StrategyCodeEnum,

		Message: impl Into<String>,
	) -> Self {
		Self {
			Code,

			Context: BBTreeMap::new(),

			CorrelationID: None,

			Message: Message.into(),

			Method: None,

			RetryAttempt: 0,

			Source: None,

			TransportKind: String::new(),
		}
	}
}

use std::fmt;

use bbtree::unsync::BBTreeMap;

use crate::Transport::Strategy::Code;
use super::super::MessageErrorRow;
