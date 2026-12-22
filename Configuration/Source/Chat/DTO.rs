//! # Chat::DTO: chat participant and session data transfer objects
//!
//! ## Contract
//!
//! - `ChatSessionStatus` and `ChatCopyKind`: fixed discriminant enums
//!   mirroring VS Code's chat enums.
//! - `ChatParticipant`, `ChatSessionItem`, `ChatSession`, `ChatRequest`,
//!   `ChatResponse` and `ChatDebugEvent`: serializable shapes for the `chat`
//!   namespace, fields serialised `camelCase`.
//! - `MUST NOT` renumber the enums: Cocoon reads the discriminants as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde
//!   enum deserialization).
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
