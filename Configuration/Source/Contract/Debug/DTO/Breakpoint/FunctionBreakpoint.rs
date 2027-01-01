//! # Debug::DTO::Breakpoint::FunctionBreakpoint: A function breakpoint

/// A function breakpoint.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BreakpointFunctionBreakpoint {
	/// The breakpoint's base fields.
	pub Breakpoint: super::Breakpoint::BreakpointBreakpoint,

	/// The function name to break on.
	pub FunctionName: String,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
