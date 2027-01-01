//! # LanguageModel::DTO::Chat::LanguageModelChatTool: One tool the model may call

/// One tool the model may call.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatLanguageModelChatTool {
	/// The tool's name.
	pub Name: String,

	/// The tool's description.
	pub Description: String,

	/// The tool's JSON input schema.
	pub InputSchema: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
