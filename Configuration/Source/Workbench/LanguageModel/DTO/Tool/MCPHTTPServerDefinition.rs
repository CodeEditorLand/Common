//! # LanguageModel::DTO::Tool::MCPHTTPServerDefinition: An HTTP MCP server definition

/// An HTTP MCP server definition.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ToolMCPHTTPServerDefinition {
	/// The server's display label.
	pub Label: String,

	/// The server's URI.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: String,

	/// Extra HTTP headers.
	pub Headers: Option<Value>,

	/// The server's version.
	pub Version: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
