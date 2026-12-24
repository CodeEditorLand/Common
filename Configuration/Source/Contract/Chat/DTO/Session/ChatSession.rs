//! # Chat::DTO::Session::ChatSession: One chat session

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One chat session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The session's identifier.
	pub ID:String,

	/// The session's display title.
	pub Title:String,

	/// The session's status.
	pub Status:Option<super::ChatSessionStatus::Enum>,
}
