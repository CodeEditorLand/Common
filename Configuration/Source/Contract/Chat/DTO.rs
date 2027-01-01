//! # Chat::DTO: chat participant and session data transfer objects
//!
//! ## Contract
//!
//! - `Session::ChatSessionStatus::SessionChatSessionStatus` and
//!   `Session::ChatCopyKind::SessionChatCopyKind`: fixed discriminant enums
//!   mirroring VS Code's chat enums.
//! - `Session::ChatParticipant::SessionChatParticipant`,
//!   `Session::ChatSessionItem::SessionChatSessionItem`,
//!   `Session::ChatSession::SessionChatSession`,
//!   `Session::ChatRequest::SessionChatRequest`,
//!   `Session::ChatResponse::SessionChatResponse` and
//!   `Session::ChatDebugEvent::SessionChatDebugEvent`: serializable shapes for
//!   the `chat` namespace, fields serialised `camelCase`.
//! - `Resource::ChatResource::ResourceChatResource`,
//!   `Resource::ChatCustomAgent::ResourceChatCustomAgent`,
//!   `Resource::ChatInstruction::ResourceChatInstruction`,
//!   `Resource::ChatSkill::ResourceChatSkill`,
//!   `Resource::ChatSlashCommand::ResourceChatSlashCommand`,
//!   `Resource::ChatHook::ResourceChatHook` and
//!   `Resource::ChatPlugin::ResourceChatPlugin`: the chat-resource shapes
//!   returned by the `chat.get*` queries.
//! - `Quota::ChatQuotaSnapshot::QuotaChatQuotaSnapshot`,
//!   `Quota::ChatRateLimitSnapshot::QuotaChatRateLimitSnapshot`,
//!   `Quota::ChatQuotaSnapshots::QuotaChatQuotaSnapshots`,
//!   `Resource::ChatStatusItem::ResourceChatStatusItem`,
//!   `Quota::RemoteAgentHost::QuotaRemoteAgentHost`,
//!   `Quota::ChatMappedEditsRequest::QuotaChatMappedEditsRequest` and
//!   `Quota::ChatMappedEditsResult::QuotaChatMappedEditsResult`: the quota,
//!   status-item, remote-agent-host and mapped-edits shapes.
//! - `MUST NOT` renumber the enums: Cocoon reads the discriminants as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate chat part payloads; `Request`, `Response` and `Parts`
//!   stay opaque `Value`s.
//! - Does not model chat events; they cross the Sky event channel.

/// chat session, request and response DTOs
#[path = "DTO/Session.rs"]
pub mod Session;

/// chat resource, agent, instruction, skill, hook and plugin DTOs
#[path = "DTO/Resource.rs"]
pub mod Resource;

/// chat quota, remote-agent-host and mapped-edit DTOs
#[path = "DTO/Quota.rs"]
pub mod Quota;
