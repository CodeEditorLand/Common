//! # Chat::DTO::Session::ChatSessionItem: One chat session item in the session list

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One chat session item in the session list.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The session's identifier.
	pub ID:String,

	/// The session's display title.
	pub Label:String,

	/// The session's status.
	pub Status:Option<super::ChatSessionStatus::Enum>,

	/// The session's optional description.
	pub Description:Option<String>,
}
