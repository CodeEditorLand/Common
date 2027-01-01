//! # LanguageModel::DTO: language-model and MCP data transfer objects
//!
//! ## Contract
//!
//! - `Chat::LanguageModelChatMessageRole::ChatLanguageModelChatMessageRole`:
//!   fixed discriminant enum mirroring VS Code's
//!   `Chat::LanguageModelChatMessageRole::ChatLanguageModelChatMessageRole`.
//! - `Chat::LanguageModelChatMessage::ChatLanguageModelChatMessage`,
//!   `Chat::LanguageModelChatTool::ChatLanguageModelChatTool`,
//!   `Chat::LanguageModelToolCall::ChatLanguageModelToolCall`,
//!   `Chat::LanguageModelToolResult::ChatLanguageModelToolResult`,
//!   `Tool::MCPStdioServerDefinition::ToolMCPStdioServerDefinition` and
//!   `Tool::MCPHTTPServerDefinition::ToolMCPHTTPServerDefinition`: serializable
//!   shapes for the `lm` namespace, fields serialised `camelCase`.
//! - `Tool::LanguageModelToolInformation::ToolLanguageModelToolInformation`,
//!   `Tool::LanguageModelToolDefinition::ToolLanguageModelToolDefinition` and
//!   `Tool::LanguageModelProxy::ToolLanguageModelProxy`: the tool-description
//!   and model-proxy shapes.
//! - `MUST NOT` renumber the role enum: Cocoon reads the discriminant as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate message part payloads or tool JSON schemas: they stay
//!   opaque `Value`s.
//! - Does not model model-change events; they cross the Sky event channel.

/// language-model chat message, tool and result DTOs
pub mod Chat;

/// MCP server definition, tool information and proxy DTOs
pub mod Tool;
