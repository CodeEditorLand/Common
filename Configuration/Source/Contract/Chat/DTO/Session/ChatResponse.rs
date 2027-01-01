//! # Chat::DTO::Session::ChatResponse: One chat response

/// One chat response.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionChatResponse {

	/// The response's parts, opaque because each part kind has its own shape.
	pub Parts:Vec<Value>,

	/// The response's metadata.
	pub Metadata:Option<Value>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
