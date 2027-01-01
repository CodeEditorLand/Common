//! # Chat::DTO::Session::ChatCopyKind: What a chat copy action copies

/// What a chat copy action copies.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SessionChatCopyKind {

	/// Copy the whole response.
	Action = 1,

	/// Copy a code block.
	CodeBlock = 2,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
