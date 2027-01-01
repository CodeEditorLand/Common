//! # LanguageModel::DTO::Chat::LanguageModelToolResult: The result of one tool call

/// The result of one tool call.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatLanguageModelToolResult {

	/// The result's content parts, opaque because each part kind has its own
	/// shape.
	pub Content:Vec<Value>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
