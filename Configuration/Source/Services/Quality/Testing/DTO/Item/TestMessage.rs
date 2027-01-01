//! # Testing::DTO::Item::TestMessage: One test message

/// One test message.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemTestMessage {
	/// The message text.
	pub Message: String,

	/// The message's severity.
	pub Severity: Option<u8>,

	/// The stack frames associated with the message.
	pub StackTrace:
		Vec<super::TestMessageStackFrame::ItemTestMessageStackFrame>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
