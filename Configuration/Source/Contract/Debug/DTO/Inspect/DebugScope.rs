//! # Debug::DTO::Inspect::DebugScope: One debug scope

/// One debug scope.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InspectDebugScope {
	/// The scope's display name.
	pub Name: String,

	/// The scope's variables reference.
	pub VariablesReference: u32,

	/// Whether the scope is expensive to evaluate.
	pub Expensive: bool,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
