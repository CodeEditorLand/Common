//! # LanguageModel::DTO::Tool::McpHttpServerDefinition: An HTTP MCP server definition

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// An HTTP MCP server definition.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The server's display label.
	pub Label:String,

	/// The server's URI.
	pub URI:String,

	/// Extra HTTP headers.
	pub Headers:Option<Value>,

	/// The server's version.
	pub Version:Option<String>,
}
