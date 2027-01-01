//! # Chat::DTO::Session::ChatParticipant: One chat participant

/// One chat participant.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionChatParticipant {
	/// The participant's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The participant's display name.
	pub Name: String,

	/// The participant's optional description.
	pub Description: Option<String>,

	/// The participant's optional icon path.
	pub IconPath: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
