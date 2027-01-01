//! # Debug::DTO::Adapter::DebugAdapterNamedPipeServer: A named-pipe debug adapter descriptor

/// A named-pipe debug adapter descriptor.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AdapterDebugAdapterNamedPipeServer {

	/// The named pipe's path.
	pub Path:String,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
