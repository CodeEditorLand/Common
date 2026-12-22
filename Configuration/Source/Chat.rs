//! # Chat: the chat-participant and chat-session contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the `chat` namespace
//!   surface: `RegisterChatParticipant`, `UnregisterChatParticipant`,
//!   `RegisterChatSessionItemProvider`, `RegisterChatSessionContentProvider`,
//!   `RegisterChatOutputRenderer`, `RegisterChatDebugLogProvider` and
//!   `RegisterChatResourceContextProvider`.
//! - `MUST` identify a participant or provider by its string identifier and
//!   the handle the extension host assigned (mechanism: shared parameter
//!   types).
//! - `MUST` carry request/response payloads as opaque `Value`s because the
//!   chat protocol has many part kinds (mechanism: `Value` parameters).
//! - Refuses a failed chat operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not run language models, own chat history or stream tokens: the
//!   host and `LanguageModel` own model execution.
//! - Does not model chat events (`onDidChangeChatModels`,
//!   `onDidReceiveChatDebugEvent`); those cross the Sky event channel.
//! - Does not cover proposed chat APIs beyond registration.

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};

/// Data transfer objects for the chat surface.
pub mod DTO;

/// The `chat` namespace contract for an environment component: participant
/// and session-provider registration.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Registers a chat participant.
	async fn RegisterChatParticipant(
		&self,

		ParticipantID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Common::Enum>;

	/// Removes the chat participant registered for `ParticipantID`.
	async fn UnregisterChatParticipant(
		&self,

		ParticipantID:String,
	) -> Result<(), Common::Enum>;

	/// Registers a chat session item provider.
	async fn RegisterChatSessionItemProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Registers a chat session content provider.
	async fn RegisterChatSessionContentProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Registers a chat output renderer for `ViewType`.
	async fn RegisterChatOutputRenderer(
		&self,

		ViewType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Registers a chat debug-log provider.
	async fn RegisterChatDebugLogProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum>;

	/// Registers a chat resource-context provider.
	async fn RegisterChatResourceContextProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,
	) -> Result<(), Common::Enum>;
}
