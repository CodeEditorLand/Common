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
//!
//! ## Limits
//!
//! - Land ships no chat model backend, agent host or `defaultChatAgent`: the
//!   extension host's chat flows are owned by the stock renderer's
//!   `MainThreadChatAgents2`/`MainThreadChatSessions` customers (Cocoon
//!   raw-relays to the stock workbench), and the explicit disable/hide decision
//!   is the upstream setting derived from `ChatAIDisabledSettingId` in the
//!   generated ConfigurationModel and seeded by Mountain's settings-policy
//!   owner plus Wind's product-owned `defaultChatAgent`
//!   pass-through/structural placeholder. No environment provider implements a
//!   chat contract in Land.
//! - Does not run language models, own chat history or stream tokens: the host
//!   and `LanguageModel` own model execution.

/// Data transfer objects for the chat wire surface.
#[path = "Chat/DTO.rs"]
pub mod DTO;
