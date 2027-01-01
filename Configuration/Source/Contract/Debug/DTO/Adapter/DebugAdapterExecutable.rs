//! # Debug::DTO::Adapter::DebugAdapterExecutable: An executable debug adapter descriptor

/// An executable debug adapter descriptor.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AdapterDebugAdapterExecutable {
	/// The executable's command.
	pub Command: String,

	/// The command's arguments.
	pub Args: Vec<String>,

	/// The command's environment.
	pub Env: Option<Value>,

	/// The adapter's working directory.
	#[serde(rename = "cwd", alias = "cWD")]
	pub CWD: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
