//! # LanguageModel::DTO: language-model and MCP data transfer objects
//!
//! ## Contract
//!
//! - `Chat::LanguageModelChatMessageRole::Enum`: fixed discriminant enum
//!   mirroring VS Code's `Chat::LanguageModelChatMessageRole::Enum`.
//! - `Chat::LanguageModelChatMessage::Struct`,
//!   `Chat::LanguageModelChatTool::Struct`,
//!   `Chat::LanguageModelToolCall::Struct`,
//!   `Chat::LanguageModelToolResult::Struct`,
//!   `Tool::McpStdioServerDefinition::Struct` and
//!   `Tool::McpHttpServerDefinition::Struct`: serializable shapes for the `lm`
//!   namespace, fields serialised `camelCase`.
//! - `Tool::LanguageModelToolInformation::Struct`,
//!   `Tool::LanguageModelToolDefinition::Struct` and
//!   `Tool::LanguageModelProxy::Struct`: the tool-description and model-proxy
//!   shapes.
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
