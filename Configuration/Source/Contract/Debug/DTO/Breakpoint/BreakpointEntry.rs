//! # Debug::DTO::Breakpoint::BreakpointEntry: One breakpoint stored in Mountain's debug state

/// One breakpoint stored in Mountain's debug state.
///
/// Mirrors the flat `debug:addBreakpoints` IPC argument shape.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BreakpointBreakpointEntry {
	/// Opaque identifier assigned by VS Code (a UUID string).
	#[serde(rename = "id", alias = "iD")]
	pub ID: String,

	/// Breakpoint::Breakpoint::BreakpointBreakpoint kind: `source`,
	/// `function`, `data`, etc.
	#[serde(default)]
	pub Kind: String,

	/// Source URI string (present for source breakpoints).
	#[serde(default, rename = "uri", alias = "uRI")]
	pub URI: String,

	/// One-based line number (present for source breakpoints).
	#[serde(default)]
	pub Line: u64,

	/// One-based column (optional, source breakpoints).
	#[serde(default)]
	pub Column: Option<u64>,

	/// Whether the breakpoint is currently enabled.
	#[serde(default = "super::DefaultTrue::Fn")]
	pub Enabled: bool,

	/// Raw JSON value of the full breakpoint payload, preserved so
	/// `debug:getBreakpoints` can round-trip the original shape.
	#[serde(skip)]
	pub Raw: Value,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
