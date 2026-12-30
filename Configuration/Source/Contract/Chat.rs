//! # Chat: the chat-participant and chat-session contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the `chat` namespace
//!   surface: `RegisterChatParticipant`, `UnregisterChatParticipant`,
//!   `RegisterChatSessionItemProvider`, `RegisterChatSessionContentProvider`,
//!   `RegisterChatOutputRenderer`, `RegisterChatDebugLogProvider` and
//!   `RegisterChatResourceContextProvider`.
//! - The remaining provider surface (`RegisterChatCustomAgentProvider`,
//!   `RegisterChatInstructionsProvider`, `RegisterChatPromptFileProvider`,
//!   `RegisterChatSkillProvider`, `RegisterChatHookProvider`,
//!   `RegisterChatParticipantDetectionProvider`,
//!   `RegisterChatSessionCustomizationProvider`,
//!   `RegisterChatSessionItemController`,
//!   `RegisterChatWorkspaceContextProvider`,
//!   `RegisterChatAttachContextProvider`,
//!   `RegisterChatExplicitContextProvider`, `RegisterChatTabContextProvider`,
//!   `UnregisterChatContextProvider`, `RegisterMappedEditsProvider`,
//!   `RegisterMappedEditsProvider2`, `RegisterRemoteAgentHost`,
//!   `CreateChatStatusItem`, `UpdateChatStatusItem`, `DisposeChatStatusItem`
//!   and `UpdateChatQuotas`) is declared with honest defaults returning
//!   `Common::Enum::NotImplemented`.
//! - `GetCustomAgents`, `GetInstructions`, `GetSkills`, `GetSlashCommands`,
//!   `GetHooks` and `GetPlugins` default to an empty list.
//! - `MUST` identify a participant or provider by its string identifier and the
//!   handle the extension host assigned (mechanism: shared parameter types).
//! - `MUST` carry request/response payloads as opaque `Value`s because the chat
//!   protocol has many part kinds (mechanism: `Value` parameters).
//! - Refuses a failed chat operation with `Common::Enum` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - No environment provider implements this contract in Land: the extension
//!   host's chat flows are owned by the stock renderer's
//!   `MainThreadChatAgents2`/`MainThreadChatSessions` customers, which Cocoon
//!   raw-relays to the stock workbench. The defaults above therefore return
//!   `NotImplemented` or empty lists explicitly instead of a silent stub.
//!   Land ships no chat model backend, agent host or `defaultChatAgent`; the
//!   workbench keeps chat setup, entitlements and the chat view hidden unless
//!   an installed extension contributes a participant with its own model
//!   provider.
//! - Does not run language models, own chat history or stream tokens: the host
//!   and `LanguageModel` own model execution.
//! - Does not deliver event payloads itself: the `OnDid*` subscriptions record
//!   a listener handle (the reserved `SubscriptionProvider` registry, which is
//!   bookkeeping only) and delivery is out-of-band; there is no chat Sky event
//!   channel.
//! - Does not cover proposed chat APIs beyond the registration, query and
//!   subscription surface declared here.

/// Data transfer objects for the chat surface.
#[path = "Chat/DTO.rs"]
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

	/// Registers a custom-agent provider.
	async fn RegisterChatCustomAgentProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderID, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatCustomAgentProvider".to_string(),
		})
	}

	/// Registers an instructions provider.
	async fn RegisterChatInstructionsProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderID, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatInstructionsProvider".to_string(),
		})
	}

	/// Registers a prompt-file provider.
	async fn RegisterChatPromptFileProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderID, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatPromptFileProvider".to_string(),
		})
	}

	/// Registers a skill provider.
	async fn RegisterChatSkillProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderID, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatSkillProvider".to_string(),
		})
	}

	/// Registers a hook provider.
	async fn RegisterChatHookProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderID, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatHookProvider".to_string(),
		})
	}

	/// Registers a chat participant-detection provider.
	async fn RegisterChatParticipantDetectionProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatParticipantDetectionProvider"
				.to_string(),
		})
	}

	/// Registers a chat-session customization provider for `SessionType`.
	async fn RegisterChatSessionCustomizationProvider(
		&self,

		SessionType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Metadata:Value,
	) -> Result<(), Common::Enum> {
		let _ = (SessionType, ProviderHandle, SideCarIdentifier, Metadata);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatSessionCustomizationProvider"
				.to_string(),
		})
	}

	/// Registers a chat-session item controller.
	async fn RegisterChatSessionItemController(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderID, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatSessionItemController".to_string(),
		})
	}

	/// Registers a chat workspace-context provider.
	async fn RegisterChatWorkspaceContextProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderID, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatWorkspaceContextProvider"
				.to_string(),
		})
	}

	/// Registers a chat attach-context provider.
	async fn RegisterChatAttachContextProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderID, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatAttachContextProvider".to_string(),
		})
	}

	/// Registers a chat explicit-context provider.
	async fn RegisterChatExplicitContextProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderID, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatExplicitContextProvider".to_string(),
		})
	}

	/// Registers a chat tab-context provider for `SelectorDTO`.
	async fn RegisterChatTabContextProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		SelectorDTO:Value,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderID, ProviderHandle, SideCarIdentifier, SelectorDTO);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterChatTabContextProvider".to_string(),
		})
	}

	/// Removes the chat context provider registered for `ProviderID`.
	async fn UnregisterChatContextProvider(
		&self,

		ProviderID:String,
	) -> Result<(), Common::Enum> {
		let _ = ProviderID;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::UnregisterChatContextProvider".to_string(),
		})
	}

	/// Registers the legacy mapped-edits provider for `SelectorDTO`.
	async fn RegisterMappedEditsProvider(
		&self,

		SelectorDTO:Value,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (SelectorDTO, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterMappedEditsProvider".to_string(),
		})
	}

	/// Registers a mapped-edits provider (v2).
	async fn RegisterMappedEditsProvider2(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterMappedEditsProvider2".to_string(),
		})
	}

	/// Registers a remote agent host.
	async fn RegisterRemoteAgentHost(
		&self,

		Name:String,

		Address:String,

		ConnectionToken:Option<String>,
	) -> Result<(), Common::Enum> {
		let _ = (Name, Address, ConnectionToken);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::RegisterRemoteAgentHost".to_string(),
		})
	}

	/// Creates a chat status item and returns its handle.
	async fn CreateChatStatusItem(
		&self,

		ID:String,
	) -> Result<u32, Common::Enum> {
		let _ = ID;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::CreateChatStatusItem".to_string(),
		})
	}

	/// Updates the chat status item identified by `Handle`.
	async fn UpdateChatStatusItem(
		&self,

		Handle:u32,

		Item:DTO::Resource::ChatStatusItem::Struct,
	) -> Result<(), Common::Enum> {
		let _ = (Handle, Item);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::UpdateChatStatusItem".to_string(),
		})
	}

	/// Disposes the chat status item identified by `Handle`.
	async fn DisposeChatStatusItem(
		&self,

		Handle:u32,
	) -> Result<(), Common::Enum> {
		let _ = Handle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::DisposeChatStatusItem".to_string(),
		})
	}

	/// Pushes quota snapshot data from the extension host.
	async fn UpdateChatQuotas(
		&self,

		Quotas:DTO::Quota::ChatQuotaSnapshots::Struct,
	) -> Result<(), Common::Enum> {
		let _ = Quotas;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::UpdateChatQuotas".to_string(),
		})
	}

	/// Returns every custom agent.
	async fn GetCustomAgents(
		&self,
	) -> Result<Vec<DTO::Resource::ChatCustomAgent::Struct>, Common::Enum> {
		Ok(Vec::new())
	}

	/// Returns every instruction resource.
	async fn GetInstructions(
		&self,
	) -> Result<Vec<DTO::Resource::ChatInstruction::Struct>, Common::Enum> {
		Ok(Vec::new())
	}

	/// Returns every skill resource.
	async fn GetSkills(
		&self,
	) -> Result<Vec<DTO::Resource::ChatSkill::Struct>, Common::Enum> {
		Ok(Vec::new())
	}

	/// Returns every slash-command resource.
	async fn GetSlashCommands(
		&self,
	) -> Result<Vec<DTO::Resource::ChatSlashCommand::Struct>, Common::Enum>
	{
		Ok(Vec::new())
	}

	/// Returns every hook configuration resource.
	async fn GetHooks(
		&self,
	) -> Result<Vec<DTO::Resource::ChatHook::Struct>, Common::Enum> {
		Ok(Vec::new())
	}

	/// Returns every installed agent plugin.
	async fn GetPlugins(
		&self,
	) -> Result<Vec<DTO::Resource::ChatPlugin::Struct>, Common::Enum> {
		Ok(Vec::new())
	}

	/// Subscribes to `chat.onDidChangeCustomAgents` for `ListenerHandle`.
	async fn OnDidChangeCustomAgents(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::OnDidChangeCustomAgents".to_string(),
		})
	}

	/// Subscribes to `chat.onDidChangeInstructions` for `ListenerHandle`.
	async fn OnDidChangeInstructions(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::OnDidChangeInstructions".to_string(),
		})
	}

	/// Subscribes to `chat.onDidChangeSkills` for `ListenerHandle`.
	async fn OnDidChangeSkills(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::OnDidChangeSkills".to_string(),
		})
	}

	/// Subscribes to `chat.onDidChangeSlashCommands` for `ListenerHandle`.
	async fn OnDidChangeSlashCommands(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::OnDidChangeSlashCommands".to_string(),
		})
	}

	/// Subscribes to `chat.onDidChangeHooks` for `ListenerHandle`.
	async fn OnDidChangeHooks(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::OnDidChangeHooks".to_string(),
		})
	}

	/// Subscribes to `chat.onDidChangePlugins` for `ListenerHandle`.
	async fn OnDidChangePlugins(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::OnDidChangePlugins".to_string(),
		})
	}

	/// Subscribes to chat quota changes for `ListenerHandle`.
	async fn OnDidChangeChatQuotas(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::OnDidChangeChatQuotas".to_string(),
		})
	}

	/// Subscribes to chat session changes for `ListenerHandle`.
	async fn OnDidChangeChatSessions(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::OnDidChangeChatSessions".to_string(),
		})
	}

	/// Subscribes to chat debug events for `ListenerHandle`.
	async fn OnDidReceiveChatDebugEvent(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::OnDidReceiveChatDebugEvent".to_string(),
		})
	}

	/// Subscribes to `chat.onDidDisposeChatSession` for `ListenerHandle`.
	async fn OnDidDisposeChatSession(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Chat::OnDidDisposeChatSession".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};
