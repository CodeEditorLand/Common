//! # Chat: the chat-participant and chat-session wire DTO module
//!
//! ## Contract
//!
//! - Declares only the chat DTO module (`Chat/DTO`). The chat capability
//!   surface is not a parallel Rust trait: every typed boundary member is a
//!   `Common::Surface::Descriptor::Struct` row derived from upstream VS Code
//!   facts (`VSCodeDTSSurface` for the `vscode.chat` extension API and
//!   `MainThreadProtocol` for the stock `MainThreadChatAgents2`/
//!   `MainThreadChatSessions` raw-relay rows).
//! - `MUST` keep the DTOs as serializable wire shapes shared by Mountain and
//!   the sidecars.
//! - The chat and language-model capability is stock-renderer-owned in every
//!   variant whose workbench and extension host run: the generated
//!   `MainThreadChatAgents2`/`MainThreadChatSessions`/
//!   `MainThreadLanguageModels`/
//!   `MainThreadLanguageModelTools`/`MainThreadEmbeddings` rows are
//!   `StockRenderer` (`MountainForward=false`), Cocoon raw-relays those
//!   MainThread frames to the stock workbench, and the stock workbench's
//!   `ExtHostChatAgents2`/`ExtHostChatProvider`/`ExtHostChatSessionsShape`/
//!   `ExtHostLanguageModelsShape`/`ExtHostLanguageModelTools` provider
//!   callbacks travel over the generated reverse routes and the renderer's
//!   ext-host RPC port. Sky installs no chat or language-model bridge.
//! - `MUST` keep provider availability in the canonical typed owner:
//!   `Common::Generated::ProviderRegistration` (`Family::Chat`) plus the stock
//!   workbench's own activation rule (`chatIsEnabled` becomes true only when a
//!   registered default chat participant receives an implementation). Chat and
//!   language models work with any installed extension that contributes a chat
//!   participant or `lm` provider pointed at a configurable model endpoint.
//! - `MUST` keep the out-of-box model-endpoint contract typed:
//!   `Chat/ModelEndpoint` (`Endpoint::ModelEndpoint`,
//!   `Request::ModelEndpointRequest`, `Response::ModelEndpointResponse`) owns
//!   the OpenAI-compatible request/response shapes and `Endpoint::Vendor`
//!   (`land`) the registration identity; the Mountain `languageModelEndpoint`
//!   host channel (`describe`/`complete`) resolves the configured endpoint and
//!   performs the completion over the shared outbound client. An unconfigured
//!   endpoint keeps the stock honest unavailable state.
//!
//! ## Limits
//!
//! - Land ships no default model, endpoint or credential, no agent host and no
//!   `defaultChatAgent`; the upstream Copilot extension stays withheld
//!   (`Rest::Exclude::BuiltIn` `Decision::Proprietary`), so Land never
//!   advertises or installs Copilot. The capability is not a
//!   `DisabledCapability`: an OpenAI-compatible endpoint named by the host
//!   environment reaches the stock workbench through the `Chat/ModelEndpoint`
//!   contract; without one the stock workbench keeps the honest unavailable
//!   state (no fabricated participant, model, credentials or empty session, and
//!   no forced `chat.disableAIFeatures` override).
//! - The 17 stock main-process agent-host channels (`agentHost*`, the SSH, WSL,
//!   dev-container and tunnel remote agent hosts, `appleContainerInstaller` and
//!   `cloudSandboxPortRelay`) are Electron shared-process services Land does
//!   not ship; they stay explicit typed disabled rows
//!   (`Common::Workbench::IPC::Channel::Route::StockChannel`, reason
//!   `AgentHostAbsent`) and the requested-channel gate reports them through
//!   Mountain's `KnownUnserved` projection. Remote agent-host sessions are a
//!   typed Disabled cell, never a silent no-op.
//! - Does not run language models, own chat history or stream tokens: the stock
//!   workbench and the registered extension providers own model execution.

/// Data transfer objects for the chat wire surface.
#[path = "Chat/DTO.rs"]
pub mod DTO;

/// The Land out-of-box OpenAI-compatible model-endpoint contract.
#[path = "Chat/ModelEndpoint.rs"]
pub mod ModelEndpoint;
