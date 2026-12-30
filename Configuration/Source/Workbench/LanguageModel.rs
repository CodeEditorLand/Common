//! # LanguageModel: the language-model, tool and embedding contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the `lm` namespace
//!   surface: `SelectChatModels`, `RegisterLanguageModelChatProvider`,
//!   `RegisterTool`, `InvokeTool`, `ComputeEmbeddings`,
//!   `RegisterEmbeddingsProvider` and `RegisterMCPServerDefinitionProvider`.
//! - `RegisterLanguageModelProxyProvider`, `RegisterIgnoredFileProvider`,
//!   `RegisterToolDefinition`, `IsFileIgnored`, `OnDidChangeChatModels` and
//!   `OnDidChangeEmbeddingModels` are provided methods with honest defaults;
//!   `GetTools` defaults to an empty list and `IsFileIgnored` to `false`.
//! - `MUST` return the matching models as opaque `Value`s so the caller does
//!   not depend on a concrete model descriptor (mechanism: `Vec<Value>`).
//! - `MUST` identify a tool, model or MCP provider by its string identifier
//!   (mechanism: shared parameter types).
//! - Refuses a failed model operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - No environment provider implements this contract in Land: the extension
//!   host's language-model flows are owned by the stock renderer's
//!   `MainThreadLanguageModels`/`MainThreadLanguageModelTools`/
//!   `MainThreadEmbeddings` customers, which Cocoon raw-relays to the stock
//!   workbench. The defaults above therefore return `NotImplemented` or empty
//!   lists explicitly instead of a silent stub; Land ships no model backend.
//! - Does not call a model vendor directly or own token accounting: the host
//!   and the registered providers own model execution.
//! - Does not deliver event payloads itself: the `OnDidChange*` subscriptions
//!   record a listener handle (the reserved `SubscriptionProvider` registry,
//!   which is bookkeeping only) and delivery is out-of-band through the
//!   Cocoon reverse notifications sent by the refresh helpers
//!   (`ExtHostChatProvider$onChatModelsChange`,
//!   `ExtHostEmbeddings$acceptEmbeddingModels`).
//! - Does not validate tool schemas or MCP server definitions.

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
	async fn RegisterMCPServerDefinitionProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Registers a language-model proxy provider.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire model proxies.
	async fn RegisterLanguageModelProxyProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"LanguageModel::RegisterLanguageModelProxyProvider"
				.to_string(),
		})
	}

	/// Registers an ignored-file provider.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire ignored-file providers.
	async fn RegisterIgnoredFileProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"LanguageModel::RegisterIgnoredFileProvider"
				.to_string(),
		})
	}

	/// Registers a tool with its full definition.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire tool definitions.
	async fn RegisterToolDefinition(
		&self,

		Definition:DTO::Tool::LanguageModelToolDefinition::Struct,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (Definition, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"LanguageModel::RegisterToolDefinition".to_string(),
		})
	}

	/// Returns every registered tool's information.
	async fn GetTools(
		&self,
	) -> Result<
		Vec<DTO::Tool::LanguageModelToolInformation::Struct>,
		Common::Enum,
	> {
		Ok(Vec::new())
	}

	/// Reports whether `URI` is ignored by the registered ignored-file
	/// providers.
	async fn IsFileIgnored(&self, URI:Url) -> Result<bool, Common::Enum> {
		let _ = URI;

		Ok(false)
	}

	/// Subscribes to `lm.onDidChangeChatModels` for `ListenerHandle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire model-change events.
	async fn OnDidChangeChatModels(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"LanguageModel::OnDidChangeChatModels".to_string(),
		})
	}

	/// Subscribes to `lm.onDidChangeEmbeddingModels` for `ListenerHandle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire embedding-model events.
	async fn OnDidChangeEmbeddingModels(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"LanguageModel::OnDidChangeEmbeddingModels".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};
