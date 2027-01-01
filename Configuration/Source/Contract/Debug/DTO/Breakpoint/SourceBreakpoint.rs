//! # Debug::DTO::Breakpoint::SourceBreakpoint: A breakpoint in a source file

/// A breakpoint in a source file.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BreakpointSourceBreakpoint {
	/// The breakpoint's base fields.
	pub Breakpoint: super::Breakpoint::BreakpointBreakpoint,

	/// The source URI.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: String,

	/// The breakpoint's line.
	pub Line: u32,

	/// The breakpoint's optional column.
	pub Column: Option<u32>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
