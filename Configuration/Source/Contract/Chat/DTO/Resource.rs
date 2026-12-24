//! # Chat::DTO::Resource: chat resource, agent, instruction, skill, hook and plugin DTOs

/// A chat-related resource (`ChatResource`).
#[path = "Resource/ChatResource.rs"]
pub mod ChatResource;

/// A custom chat agent resource.
#[path = "Resource/ChatCustomAgent.rs"]
pub mod ChatCustomAgent;

/// An instruction file resource.
#[path = "Resource/ChatInstruction.rs"]
pub mod ChatInstruction;

/// A skill resource.
#[path = "Resource/ChatSkill.rs"]
pub mod ChatSkill;

/// A slash-command resource.
#[path = "Resource/ChatSlashCommand.rs"]
pub mod ChatSlashCommand;

/// A hook configuration resource.
#[path = "Resource/ChatHook.rs"]
pub mod ChatHook;

/// An agent plugin resource.
#[path = "Resource/ChatPlugin.rs"]
pub mod ChatPlugin;

/// One chat status item.
#[path = "Resource/ChatStatusItem.rs"]
pub mod ChatStatusItem;
