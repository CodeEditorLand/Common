//! # Chat::DTO::Session::ChatSessionItem: One chat session item in the session list

/// One chat session item in the session list.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionChatSessionItem {
	/// The session's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The session's display title.
	pub Label: String,

	/// The session's status.
	pub Status: Option<super::ChatSessionStatus::SessionChatSessionStatus>,

	/// The session's optional description.
	pub Description: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
