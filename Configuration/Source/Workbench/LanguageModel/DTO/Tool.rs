//! # LanguageModel::DTO::Tool: MCP server definition, tool information and proxy DTOs

/// A stdio MCP server definition.
pub mod MCPStdioServerDefinition;

/// An HTTP MCP server definition.
pub mod MCPHTTPServerDefinition;

/// Information about one registered tool (`lm.tools`).
pub mod LanguageModelToolInformation;

/// A tool registered with its definition (`lm.registerToolDefinition`).
pub mod LanguageModelToolDefinition;

/// One language-model proxy returned by a proxy provider.
pub mod LanguageModelProxy;
