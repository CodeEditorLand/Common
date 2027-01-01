//! # LanguageModel::DTO::Chat::LanguageModelToolCall: One tool call requested by a model

/// One tool call requested by a model.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatLanguageModelToolCall {
	/// The call's identifier.
	#[serde(rename = "callId", alias = "callID")]
	pub CallID: String,

	/// The tool's name.
	pub Name: String,

	/// The call's input.
	pub Input: Value,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
