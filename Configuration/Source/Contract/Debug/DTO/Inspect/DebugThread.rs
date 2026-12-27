//! # Debug::DTO::Inspect::DebugThread: One debug thread

/// One debug thread.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The thread's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID:u32,

	/// The thread's display name.
	pub Name:String,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Wire-shape tests for the debug-thread DTO.
#[cfg(test)]
mod Test {
	use super::Struct;

	/// `ID` serialises as `id` and the legacy `iD` spelling still
	/// deserialises.
	#[test]
	fn IdFieldUsesCamelCaseWireName() {
		let Thread = Struct { ID:7, Name:"main".to_string() };

		let Json = serde_json::to_value(&Thread).expect("serialise");

		assert_eq!(Json, serde_json::json!({ "id": 7, "name": "main" }));

		let Legacy:Struct = serde_json::from_value(serde_json::json!({
			"iD": 7,
			"name": "main"
		}))
		.expect("legacy spelling");

		assert_eq!(Legacy, Thread);
	}
}
