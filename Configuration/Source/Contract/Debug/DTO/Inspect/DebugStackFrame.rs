//! # Debug::DTO::Inspect::DebugStackFrame: One debug stack frame

/// One debug stack frame.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InspectDebugStackFrame {
	/// The frame's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: u32,

	/// The frame's thread identifier.
	#[serde(rename = "threadId", alias = "threadID")]
	pub ThreadID: u32,

	/// The frame's display name.
	pub Name: String,

	/// The source URI.
	#[serde(rename = "sourceUri", alias = "sourceURI")]
	pub SourceURI: Option<String>,

	/// The source line.
	pub Line: u32,

	/// The source column.
	pub Column: u32,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
