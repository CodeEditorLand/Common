//! # LanguageModel: the language-model, tool and embedding contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the `lm` namespace
//!   surface: `SelectChatModels`, `RegisterLanguageModelChatProvider`,
//!   `RegisterTool`, `InvokeTool`, `ComputeEmbeddings`,
//!   `RegisterEmbeddingsProvider` and `RegisterMcpServerDefinitionProvider`.
//! - `MUST` return the matching models as opaque `Value`s so the caller does
//!   not depend on a concrete model descriptor (mechanism: `Vec<Value>`).
//! - `MUST` identify a tool, model or MCP provider by its string identifier
//!   (mechanism: shared parameter types).
//! - Refuses a failed model operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not call a model vendor directly or own token accounting: the host
//!   and the registered providers own model execution.
//! - Does not model model-change events (`onDidChangeChatModels`,
//!   `onDidChangeEmbeddingModels`); those cross the Sky event channel.
//! - Does not validate tool schemas or MCP server definitions.

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};

/// Data transfer objects for the language-model surface.
pub mod DTO;

/// The `lm` namespace contract for an environment component: chat-model
/// selection, tool invocation, embeddings and MCP server definitions.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Selects chat models matching the opaque `Selector` value.
	async fn SelectChatModels(
		&self,

		Selector:Value,
	) -> Result<Vec<Value>, Common::Enum>;

	/// Registers a language-model chat provider for `Vendor`.
	async fn RegisterLanguageModelChatProvider(
		&self,

		Vendor:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Registers a language-model tool.
	async fn RegisterTool(
		&self,

		ToolName:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Invokes the registered tool `ToolName` with `Input`.
	async fn InvokeTool(
		&self,

		ToolName:String,

		Input:Value,
	) -> Result<Value, Common::Enum>;

	/// Computes embeddings for `Inputs` with `ModelID`.
	async fn ComputeEmbeddings(
		&self,

		ModelID:String,

		Inputs:Vec<String>,
	) -> Result<Vec<Vec<f32>>, Common::Enum>;

	/// Registers an embeddings provider for `ModelID`.
	async fn RegisterEmbeddingsProvider(
		&self,

		ModelID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Registers an MCP server definition provider.
	async fn RegisterMcpServerDefinitionProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;
}
