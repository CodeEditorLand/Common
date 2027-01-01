//! # Chat::DTO::Resource::ChatPlugin: An agent plugin resource

/// An agent plugin resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResourceChatPlugin {
	/// The plugin's URI.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: String,

	/// Session types for which the plugin is offered.
	pub SessionTypes: Vec<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
