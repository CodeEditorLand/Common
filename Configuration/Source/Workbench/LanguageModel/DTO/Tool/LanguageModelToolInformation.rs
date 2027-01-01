//! # LanguageModel::DTO::Tool::LanguageModelToolInformation: Information about one registered tool (`lm.tools`)

/// Information about one registered tool (`lm.tools`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToolLanguageModelToolInformation {
	/// The tool's unique name.
	pub Name: String,

	/// The description passed to the language model.
	pub Description: String,

	/// The JSON schema for the tool's input.
	pub InputSchema: Option<Value>,

	/// Tags that roughly describe the tool's capabilities.
	pub Tags: Vec<String>,

	/// The full reference name used in agent definition files.
	pub FullReferenceName: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
