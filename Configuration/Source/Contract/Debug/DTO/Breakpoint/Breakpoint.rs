//! # Debug::DTO::Breakpoint::Breakpoint: The base shape of a breakpoint

/// The base shape of a breakpoint.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BreakpointBreakpoint {
	/// The breakpoint's identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// Whether the breakpoint is enabled.
	pub Enabled: bool,

	/// The breakpoint's condition, when one is set.
	pub Condition: Option<String>,

	/// The breakpoint's hit condition, when one is set.
	pub HitCondition: Option<String>,

	/// The breakpoint's log message, when one is set.
	pub LogMessage: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
