//! # LanguageModel::DTO::Tool::LanguageModelToolDefinition: A tool registered with its definition (`lm.registerToolDefinition`)

/// A tool registered with its definition (`lm.registerToolDefinition`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToolLanguageModelToolDefinition {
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

	/// The display name shown for the tool.
	pub DisplayName: String,

	/// The name users can reference in a prompt.
	pub ToolReferenceName: Option<String>,

	/// The description shown to users.
	pub UserDescription: Option<String>,

	/// The icon shown for the tool.
	pub Icon: Option<Value>,

	/// The model selectors for which the tool is available.
	pub Models: Vec<Value>,

	/// The toolset the tool belongs to.
	pub ToolSet: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
