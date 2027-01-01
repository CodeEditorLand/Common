//! # LanguageModel::DTO::Chat::LanguageModelChatMessage: One language-model chat message

/// One language-model chat message.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatLanguageModelChatMessage {
	/// The message's author.
	pub Role: Option<
		super::LanguageModelChatMessageRole::ChatLanguageModelChatMessageRole,
	>,

	/// The message's content, opaque because each part kind has its own
	/// shape.
	pub Content: Vec<Value>,

	/// The message's optional name.
	pub Name: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
