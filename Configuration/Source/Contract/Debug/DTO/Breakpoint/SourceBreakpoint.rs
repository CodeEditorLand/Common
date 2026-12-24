//! # Debug::DTO::Breakpoint::SourceBreakpoint: A breakpoint in a source file

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A breakpoint in a source file.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The breakpoint's base fields.
	pub Breakpoint:super::Breakpoint::Struct,

	/// The source URI.
	pub URI:String,

	/// The breakpoint's line.
	pub Line:u32,

	/// The breakpoint's optional column.
	pub Column:Option<u32>,
}
