//! # Chat::DTO: chat participant and session data transfer objects
//!
//! ## Contract
//!
//! - `ChatSessionStatus` and `ChatCopyKind`: fixed discriminant enums mirroring
//!   VS Code's chat enums.
//! - `ChatParticipant`, `ChatSessionItem`, `ChatSession`, `ChatRequest`,
//!   `ChatResponse` and `ChatDebugEvent`: serializable shapes for the `chat`
//!   namespace, fields serialised `camelCase`.
//! - `ChatResource`, `ChatCustomAgent`, `ChatInstruction`, `ChatSkill`,
//!   `ChatSlashCommand`, `ChatHook` and `ChatPlugin`: the chat-resource shapes
//!   returned by the `chat.get*` queries.
//! - `ChatQuotaSnapshot`, `ChatRateLimitSnapshot`, `ChatQuotaSnapshots`,
//!   `ChatStatusItem`, `RemoteAgentHost`, `ChatMappedEditsRequest` and
//!   `ChatMappedEditsResult`: the quota, status-item, remote-agent-host and
//!   mapped-edits shapes.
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

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The status of a chat session.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ChatSessionStatus {
	/// The session is failed.
	Failed = 0,

	/// The session completed.
	Completed = 1,

	/// The session is in progress.
	InProgress = 2,

	/// The session needs input.
	NeedsInput = 3,
}

/// What a chat copy action copies.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ChatCopyKind {
	/// Copy the whole response.
	Action = 1,

	/// Copy a code block.
	CodeBlock = 2,
}

/// One chat participant.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatParticipant {
	/// The participant's identifier.
	pub ID:String,

	/// The participant's display name.
	pub Name:String,

	/// The participant's optional description.
	pub Description:Option<String>,

	/// The participant's optional icon path.
	pub IconPath:Option<String>,
}

/// One chat session item in the session list.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatSessionItem {
	/// The session's identifier.
	pub ID:String,

	/// The session's display title.
	pub Label:String,

	/// The session's status.
	pub Status:Option<ChatSessionStatus>,

	/// The session's optional description.
	pub Description:Option<String>,
}

/// One chat session.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatSession {
	/// The session's identifier.
	pub ID:String,

	/// The session's display title.
	pub Title:String,

	/// The session's status.
	pub Status:Option<ChatSessionStatus>,
}

/// One chat request.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatRequest {
	/// The request's prompt text.
	pub Prompt:String,

	/// The participant handling the request.
	pub Participant:String,

	/// The request's command, when one was selected.
	pub Command:Option<String>,

	/// The request's references, opaque because each has its own shape.
	pub References:Vec<Value>,
}

/// One chat response.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatResponse {
	/// The response's parts, opaque because each part kind has its own shape.
	pub Parts:Vec<Value>,

	/// The response's metadata.
	pub Metadata:Option<Value>,
}

/// One chat debug event.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatDebugEvent {
	/// The event's identifier.
	pub ID:String,

	/// The event's timestamp.
	pub Timestamp:Option<u64>,

	/// The event's payload.
	pub Data:Option<Value>,
}

/// A chat-related resource (`ChatResource`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatResource {
	/// The URI of the resource file.
	pub URI:String,

	/// Optional `when` condition for offering the resource.
	pub When:Option<String>,

	/// Session types for which the resource is offered.
	pub SessionTypes:Vec<String>,
}

/// A custom chat agent resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatCustomAgent {
	/// The URI of the agent file.
	pub URI:String,

	/// The display name.
	pub Name:String,

	/// Optional description.
	pub Description:Option<String>,

	/// Where the resource was loaded from (`local`, `user`, `extension`,
	/// `plugin`, `builtin`).
	pub Source:String,

	/// Session types for which the agent is offered.
	pub SessionTypes:Vec<String>,

	/// The contributing extension identifier when `Source` is `extension`.
	pub ExtensionID:Option<String>,

	/// The contributing plugin URI when `Source` is `plugin`.
	pub PluginURI:Option<String>,

	/// Optional hint describing accepted arguments.
	pub ArgumentHint:Option<String>,

	/// Optional tool restrictions.
	pub Tools:Vec<String>,

	/// Optional model preferences.
	pub Model:Vec<String>,

	/// Whether the agent is shown as invocable.
	pub UserInvocable:bool,

	/// Whether the agent is excluded from model invocation.
	pub DisableModelInvocation:bool,

	/// Whether the agent is enabled.
	pub Enabled:bool,
}

/// An instruction file resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatInstruction {
	/// The URI of the instruction file.
	pub URI:String,

	/// The display name.
	pub Name:String,

	/// Optional description.
	pub Description:Option<String>,

	/// Where the resource was loaded from.
	pub Source:String,

	/// Session types for which the instruction is offered.
	pub SessionTypes:Vec<String>,

	/// The contributing extension identifier when `Source` is `extension`.
	pub ExtensionID:Option<String>,

	/// The contributing plugin URI when `Source` is `plugin`.
	pub PluginURI:Option<String>,

	/// The optional apply pattern.
	pub Pattern:Option<String>,
}

/// A skill resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatSkill {
	/// The URI of the skill file.
	pub URI:String,

	/// The display name.
	pub Name:String,

	/// Optional description.
	pub Description:Option<String>,

	/// Where the resource was loaded from.
	pub Source:String,

	/// Session types for which the skill is offered.
	pub SessionTypes:Vec<String>,

	/// The contributing extension identifier when `Source` is `extension`.
	pub ExtensionID:Option<String>,

	/// The contributing plugin URI when `Source` is `plugin`.
	pub PluginURI:Option<String>,

	/// Whether the skill is shown as invocable.
	pub UserInvocable:Option<bool>,

	/// Whether the skill is excluded from model invocation.
	pub DisableModelInvocation:bool,
}

/// A slash-command resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatSlashCommand {
	/// The URI of the resource file.
	pub URI:String,

	/// The display name.
	pub Name:String,

	/// Optional description.
	pub Description:Option<String>,

	/// Where the resource was loaded from.
	pub Source:String,

	/// Session types for which the command is offered.
	pub SessionTypes:Vec<String>,

	/// The contributing extension identifier when `Source` is `extension`.
	pub ExtensionID:Option<String>,

	/// The contributing plugin URI when `Source` is `plugin`.
	pub PluginURI:Option<String>,

	/// Optional hint describing accepted arguments.
	pub ArgumentHint:Option<String>,

	/// Whether the command is shown as invocable.
	pub UserInvocable:Option<bool>,
}

/// A hook configuration resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatHook {
	/// The URI of the hook configuration file.
	pub URI:String,

	/// Session types for which the hook is offered.
	pub SessionTypes:Vec<String>,

	/// Where the resource was loaded from.
	pub Source:String,

	/// The contributing extension identifier when `Source` is `extension`.
	pub ExtensionID:Option<String>,

	/// The contributing plugin URI when `Source` is `plugin`.
	pub PluginURI:Option<String>,
}

/// An agent plugin resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatPlugin {
	/// The plugin's URI.
	pub URI:String,

	/// Session types for which the plugin is offered.
	pub SessionTypes:Vec<String>,
}

/// One category's quota snapshot.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatQuotaSnapshot {
	/// The percentage of quota remaining.
	pub PercentRemaining:f64,

	/// Whether the quota is unlimited.
	pub Unlimited:bool,

	/// Whether the category has a quota.
	pub HasQuota:Option<bool>,

	/// The reset timestamp, when one is known.
	pub ResetAt:Option<u64>,

	/// Whether usage-based billing is active.
	pub UsageBasedBilling:Option<bool>,

	/// The entitlement amount, when known.
	pub Entitlement:Option<f64>,

	/// The remaining quota, when known.
	pub QuotaRemaining:Option<f64>,
}

/// One category's rate-limit snapshot.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatRateLimitSnapshot {
	/// The percentage remaining.
	pub PercentRemaining:f64,

	/// Whether the rate limit is unlimited.
	pub Unlimited:bool,

	/// The reset date, when one is known.
	pub ResetDate:Option<String>,
}

/// The quota snapshot data covering all categories.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatQuotaSnapshots {
	/// The reset date, when one is known.
	pub ResetDate:Option<String>,

	/// Whether the reset date carries a time component.
	pub ResetDateHasTime:Option<bool>,

	/// Whether usage-based billing is active.
	pub UsageBasedBilling:Option<bool>,

	/// Whether the plan can be upgraded.
	pub CanUpgradePlan:Option<bool>,

	/// The chat quota snapshot.
	pub Chat:Option<ChatQuotaSnapshot>,

	/// The completions quota snapshot.
	pub Completions:Option<ChatQuotaSnapshot>,

	/// The premium-chat quota snapshot.
	pub PremiumChat:Option<ChatQuotaSnapshot>,

	/// Whether additional usage is enabled.
	pub AdditionalUsageEnabled:Option<bool>,

	/// The additional usage count.
	pub AdditionalUsageCount:Option<u32>,

	/// The session rate-limit snapshot.
	pub SessionRateLimit:Option<ChatRateLimitSnapshot>,

	/// The weekly rate-limit snapshot.
	pub WeeklyRateLimit:Option<ChatRateLimitSnapshot>,
}

/// One chat status item.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatStatusItem {
	/// The item's identifier.
	pub ID:String,

	/// The text shown for the item.
	pub Text:Option<String>,

	/// Optional human-readable details.
	pub Detail:Option<String>,

	/// Whether the item is shown as busy.
	pub Busy:bool,

	/// The item's severity.
	pub Severity:Option<u8>,

	/// The command invoked when the item is selected.
	pub Command:Option<Value>,

	/// Accessibility information for the item.
	pub AccessibilityInformation:Option<Value>,
}

/// One remote agent host.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RemoteAgentHost {
	/// The host's display name.
	pub Name:String,

	/// The host's address (`host:port`, `ws://` or `wss://`).
	pub Address:String,

	/// The connection token the host requires, when any.
	pub ConnectionToken:Option<String>,
}

/// One mapped-edits request.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChatMappedEditsRequest {
	/// The code blocks to map, each `{ code, resource, markdownBeforeBlock?
	/// }`.
	pub CodeBlocks:Vec<Value>,

	/// The optional location hint.
	pub Location:Option<String>,

	/// The chat request identifier, when any.
	pub ChatRequestID:Option<String>,

	/// The chat request model identifier, when any.
	pub ChatRequestModel:Option<String>,

	/// The chat session identifier, when any.
	pub ChatSessionID:Option<String>,
}

/// The result of one mapped-edits request.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChatMappedEditsResult {
	/// An error message when the mapping failed.
	pub ErrorMessage:Option<String>,
}
