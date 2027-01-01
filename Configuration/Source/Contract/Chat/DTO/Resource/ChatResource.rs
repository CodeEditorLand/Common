//! # Chat::DTO::Resource::ChatResource: A chat-related resource (`ChatResource`)

/// A chat-related resource (`ChatResource`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResourceChatResource {
	/// The URI of the resource file.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: String,

	/// Optional `when` condition for offering the resource.
	pub When: Option<String>,

	/// Session types for which the resource is offered.
	pub SessionTypes: Vec<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
