//! # Debug::DTO::Session::DebugConsoleMessage: One debug-console message

/// One debug-console message.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionDebugConsoleMessage {
	/// The message text.
	pub Message: String,

	/// The message's severity.
	pub Severity: Option<u8>,

	/// The message's source.
	pub Source: Option<String>,

	/// The message's category.
	pub Category: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
