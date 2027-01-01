//! # Debug::DTO::Inspect::DebugThread: One debug thread

/// One debug thread.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InspectDebugThread {

	/// The thread's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID:u32,

	/// The thread's display name.
	pub Name:String,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
