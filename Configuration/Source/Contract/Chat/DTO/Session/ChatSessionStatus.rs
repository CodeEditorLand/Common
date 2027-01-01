//! # Chat::DTO::Session::ChatSessionStatus: The status of a chat session

/// The status of a chat session.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SessionChatSessionStatus {

	/// The session is failed.
	Failed = 0,

	/// The session completed.
	Completed = 1,

	/// The session is in progress.
	InProgress = 2,

	/// The session needs input.
	NeedsInput = 3,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
