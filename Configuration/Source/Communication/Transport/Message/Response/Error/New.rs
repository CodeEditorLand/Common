//! # Transport::Response::Error::New: Struct method

impl Struct {

	/// Creates a new error with the given code and message.
	pub fn New(Code:Code::Enum, Message:impl Into<String>) -> Self {
		Self { Code, Details:HashMap::new(), Message:Message.into() }
	}
}

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::Transport::Strategy::Code;

use super::Struct;
