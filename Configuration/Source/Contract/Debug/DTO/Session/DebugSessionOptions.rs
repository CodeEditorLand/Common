//! # Debug::DTO::Session::DebugSessionOptions: Options for starting one debug session

/// Options for starting one debug session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionDebugSessionOptions {
	/// The session that owns this session, when it is a child.
	#[serde(rename = "parentSessionId", alias = "parentSessionID")]
	pub ParentSessionID: Option<String>,

	/// Whether the parent session owns the child's lifecycle.
	pub LifecycleManagedByParent: Option<bool>,

	/// Whether the session runs without debugging.
	pub NoDebug: Option<bool>,

	/// Whether the debug UI is suppressed. Keeps VS Code's `suppressDebugUI`
	/// spelling, which `rename_all = "camelCase"` already derives from this
	/// field name.
	pub SuppressDebugUI: Option<bool>,

	/// The console mode.
	pub ConsoleMode: Option<String>,

	/// The test run identifier, when the session serves a test run.
	#[serde(rename = "testRunId", alias = "testRunID")]
	pub TestRunID: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
