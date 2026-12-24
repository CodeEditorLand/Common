//! # Debug::DTO::Adapter::DebugAdapterServer: A server debug adapter descriptor

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A server debug adapter descriptor.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The server's host.
	pub Host:String,

	/// The server's port.
	pub Port:u16,
}
