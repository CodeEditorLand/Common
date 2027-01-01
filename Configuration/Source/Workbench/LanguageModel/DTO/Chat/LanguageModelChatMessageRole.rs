//! # LanguageModel::DTO::Chat::LanguageModelChatMessageRole: Who authored a language-model chat message

/// Who authored a language-model chat message.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ChatLanguageModelChatMessageRole {

	/// The user.
	User = 1,

	/// The assistant.
	Assistant = 2,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
