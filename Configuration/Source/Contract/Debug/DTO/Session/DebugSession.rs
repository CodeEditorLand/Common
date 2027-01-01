//! # Debug::DTO::Session::DebugSession: One running debug session

/// One running debug session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionDebugSession {
	/// The session's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// The session's debug type.
	pub Type: String,

	/// The session's display name.
	pub Name: String,

	/// The workspace folder URI, when the session has one.
	pub WorkspaceFolder: Option<String>,

	/// The session's configuration.
	pub Configuration: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
