//! # LanguageModel::DTO: language-model and MCP data transfer objects
//!
//! ## Contract
//!
//! - `LanguageModelChatMessageRole`: fixed discriminant enum mirroring VS
//!   Code's `LanguageModelChatMessageRole`.
//! - `LanguageModelChatMessage`, `LanguageModelChatTool`,
//!   `LanguageModelToolCall`, `LanguageModelToolResult`,
//!   `McpStdioServerDefinition` and `McpHttpServerDefinition`: serializable
//!   shapes for the `lm` namespace, fields serialised `camelCase`.
//! - `LanguageModelToolInformation`, `LanguageModelToolDefinition` and
//!   `LanguageModelProxy`: the tool-description and model-proxy shapes.
//! - `MUST NOT` renumber the role enum: Cocoon reads the discriminant as a
//!   wire contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde
//!   enum deserialization).
//!
//! ## Limits
//!
//! - Does not validate message part payloads or tool JSON schemas: they stay
//!   opaque `Value`s.
//! - Does not model model-change events; they cross the Sky event channel.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Who authored a language-model chat message.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LanguageModelChatMessageRole {
	/// The user.
	User = 1,

	/// The assistant.
	Assistant = 2,
}

/// One language-model chat message.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LanguageModelChatMessage {
	/// The message's author.
	pub Role:Option<LanguageModelChatMessageRole>,

	/// The message's content, opaque because each part kind has its own
	/// shape.
	pub Content:Vec<Value>,

	/// The message's optional name.
	pub Name:Option<String>,
}

/// One tool the model may call.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LanguageModelChatTool {
	/// The tool's name.
	pub Name:String,

	/// The tool's description.
	pub Description:String,

	/// The tool's JSON input schema.
	pub InputSchema:Option<Value>,
}

/// One tool call requested by a model.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LanguageModelToolCall {
	/// The call's identifier.
	pub CallID:String,

	/// The tool's name.
	pub Name:String,

	/// The call's input.
	pub Input:Value,
}

/// The result of one tool call.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LanguageModelToolResult {
	/// The result's content parts, opaque because each part kind has its own
	/// shape.
	pub Content:Vec<Value>,
}

/// A stdio MCP server definition.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpStdioServerDefinition {
	/// The server's display label.
	pub Label:String,

	/// The command to launch.
	pub Command:String,

	/// The command's arguments.
	pub Args:Vec<String>,

	/// The command's environment.
	pub Env:Option<Value>,

	/// The server's version.
	pub Version:Option<String>,
}

/// An HTTP MCP server definition.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct McpHttpServerDefinition {
	/// The server's display label.
	pub Label:String,

	/// The server's URI.
	pub URI:String,

	/// Extra HTTP headers.
	pub Headers:Option<Value>,

	/// The server's version.
	pub Version:Option<String>,
}

/// Information about one registered tool (`lm.tools`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LanguageModelToolInformation {
	/// The tool's unique name.
	pub Name:String,

	/// The description passed to the language model.
	pub Description:String,

	/// The JSON schema for the tool's input.
	pub InputSchema:Option<Value>,

	/// Tags that roughly describe the tool's capabilities.
	pub Tags:Vec<String>,

	/// The full reference name used in agent definition files.
	pub FullReferenceName:Option<String>,
}

/// A tool registered with its definition (`lm.registerToolDefinition`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LanguageModelToolDefinition {
	/// The tool's unique name.
	pub Name:String,

	/// The description passed to the language model.
	pub Description:String,

	/// The JSON schema for the tool's input.
	pub InputSchema:Option<Value>,

	/// Tags that roughly describe the tool's capabilities.
	pub Tags:Vec<String>,

	/// The full reference name used in agent definition files.
	pub FullReferenceName:Option<String>,

	/// The display name shown for the tool.
	pub DisplayName:String,

	/// The name users can reference in a prompt.
	pub ToolReferenceName:Option<String>,

	/// The description shown to users.
	pub UserDescription:Option<String>,

	/// The icon shown for the tool.
	pub Icon:Option<Value>,

	/// The model selectors for which the tool is available.
	pub Models:Vec<Value>,

	/// The toolset the tool belongs to.
	pub ToolSet:Option<String>,
}

/// One language-model proxy returned by a proxy provider.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LanguageModelProxy {
	/// The proxy's URI.
	pub URI:String,

	/// The proxy's key.
	pub Key:String,
}
