//! # Chat::DTO: chat participant and session data transfer objects
//!
//! ## Contract
//!
//! - `Session::ChatSessionStatus::Enum` and `Session::ChatCopyKind::Enum`:
//!   fixed discriminant enums mirroring VS Code's chat enums.
//! - `Session::ChatParticipant::Struct`, `Session::ChatSessionItem::Struct`,
//!   `Session::ChatSession::Struct`, `Session::ChatRequest::Struct`,
//!   `Session::ChatResponse::Struct` and `Session::ChatDebugEvent::Struct`:
//!   serializable shapes for the `chat` namespace, fields serialised
//!   `camelCase`.
//! - `Resource::ChatResource::Struct`, `Resource::ChatCustomAgent::Struct`,
//!   `Resource::ChatInstruction::Struct`, `Resource::ChatSkill::Struct`,
//!   `Resource::ChatSlashCommand::Struct`, `Resource::ChatHook::Struct` and
//!   `Resource::ChatPlugin::Struct`: the chat-resource shapes returned by the
//!   `chat.get*` queries.
//! - `Quota::ChatQuotaSnapshot::Struct`,
//!   `Quota::ChatRateLimitSnapshot::Struct`,
//!   `Quota::ChatQuotaSnapshots::Struct`, `Resource::ChatStatusItem::Struct`,
//!   `Quota::RemoteAgentHost::Struct`, `Quota::ChatMappedEditsRequest::Struct`
//!   and `Quota::ChatMappedEditsResult::Struct`: the quota, status-item,
//!   remote-agent-host and mapped-edits shapes.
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
