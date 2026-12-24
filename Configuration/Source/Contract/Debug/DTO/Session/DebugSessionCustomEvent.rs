//! # Debug::DTO::Session::DebugSessionCustomEvent: A custom debug session event

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A custom debug session event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The session that emitted the event.
	pub SessionID:String,

	/// The event's name.
	pub Event:String,

	/// The event's body.
	pub Body:Option<Value>,
}
