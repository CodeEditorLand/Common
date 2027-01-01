//! # Debug::DTO::Session::DebugSessionCustomEvent: A custom debug session event

/// A custom debug session event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionDebugSessionCustomEvent {
	/// The session that emitted the event.
	#[serde(rename = "sessionId", alias = "sessionID")]
	pub SessionID: String,

	/// The event's name.
	pub Event: String,

	/// The event's body.
	pub Body: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
