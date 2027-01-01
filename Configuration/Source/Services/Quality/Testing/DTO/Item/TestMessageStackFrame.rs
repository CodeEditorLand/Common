//! # Testing::DTO::Item::TestMessageStackFrame: One stack frame in a test message

/// One stack frame in a test message.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemTestMessageStackFrame {
	/// The frame's label.
	pub Label: String,

	/// The frame's URI.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: Option<String>,

	/// The frame's position.
	pub Position: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
