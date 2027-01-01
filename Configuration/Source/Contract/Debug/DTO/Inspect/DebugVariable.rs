//! # Debug::DTO::Inspect::DebugVariable: One debug variable

/// One debug variable.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InspectDebugVariable {
	/// The variable's display name.
	pub Name: String,

	/// The variable's value text.
	pub Value: String,

	/// The variable's type name.
	pub Type: Option<String>,

	/// The variable's variables reference, when it is expandable.
	pub VariablesReference: Option<u32>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
