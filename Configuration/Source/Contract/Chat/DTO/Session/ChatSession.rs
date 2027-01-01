//! # Chat::DTO::Session::ChatSession: One chat session

/// One chat session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionChatSession {
	/// The session's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The session's display title.
	pub Title: String,

	/// The session's status.
	pub Status: Option<super::ChatSessionStatus::SessionChatSessionStatus>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
