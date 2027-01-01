//! # Chat::DTO::Session::ChatRequest: One chat request

/// One chat request.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionChatRequest {
	/// The request's prompt text.
	pub Prompt: String,

	/// The participant handling the request.
	pub Participant: String,

	/// The request's command, when one was selected.
	pub Command: Option<String>,

	/// The request's references, opaque because each has its own shape.
	pub References: Vec<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
