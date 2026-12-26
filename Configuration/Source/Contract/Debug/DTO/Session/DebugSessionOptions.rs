//! # Debug::DTO::Session::DebugSessionOptions: Options for starting one debug session

/// Options for starting one debug session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The session that owns this session, when it is a child.
	pub ParentSessionID:Option<String>,

	/// Whether the parent session owns the child's lifecycle.
	pub LifecycleManagedByParent:Option<bool>,

	/// Whether the session runs without debugging.
	pub NoDebug:Option<bool>,

	/// Whether the debug UI is suppressed.
	pub SuppressDebugUI:Option<bool>,

	/// The console mode.
	pub ConsoleMode:Option<String>,

	/// The test run identifier, when the session serves a test run.
	pub TestRunID:Option<String>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
