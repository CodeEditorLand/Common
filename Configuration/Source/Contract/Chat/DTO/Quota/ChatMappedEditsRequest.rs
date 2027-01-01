//! # Chat::DTO::Quota::ChatMappedEditsRequest: One mapped-edits request

/// One mapped-edits request.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuotaChatMappedEditsRequest {
	/// The code blocks to map, each `{ code, resource, markdownBeforeBlock?
	/// }`.
	pub CodeBlocks: Vec<Value>,

	/// The optional location hint.
	pub Location: Option<String>,

	/// The chat request identifier, when any.
	#[serde(rename = "chatRequestId", alias = "chatRequestID")]
	pub ChatRequestID: Option<String>,

	/// The chat request model identifier, when any.
	pub ChatRequestModel: Option<String>,

	/// The chat session identifier, when any.
	#[serde(rename = "chatSessionId", alias = "chatSessionID")]
	pub ChatSessionID: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
