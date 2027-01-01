//! # Chat::DTO::Session::ChatDebugEvent: One chat debug event

/// One chat debug event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionChatDebugEvent {
	/// The event's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The event's timestamp.
	pub Timestamp: Option<u64>,

	/// The event's payload.
	pub Data: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
