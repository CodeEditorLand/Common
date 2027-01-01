//! # LanguageModel::DTO::Tool::MCPStdioServerDefinition: A stdio MCP server definition

/// A stdio MCP server definition.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToolMCPStdioServerDefinition {
	/// The server's display label.
	pub Label: String,

	/// The command to launch.
	pub Command: String,

	/// The command's arguments.
	pub Args: Vec<String>,

	/// The command's environment.
	pub Env: Option<Value>,

	/// The server's version.
	pub Version: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
