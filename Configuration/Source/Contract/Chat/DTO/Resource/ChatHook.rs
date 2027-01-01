//! # Chat::DTO::Resource::ChatHook: A hook configuration resource

/// A hook configuration resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResourceChatHook {
	/// The URI of the hook configuration file.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: String,

	/// Session types for which the hook is offered.
	pub SessionTypes: Vec<String>,

	/// Where the resource was loaded from.
	pub Source: String,

	/// The contributing extension identifier when `Source` is `extension`.
	#[serde(rename = "extensionId", alias = "extensionID")]
	pub ExtensionID: Option<String>,

	/// The contributing plugin URI when `Source` is `plugin`.
	#[serde(rename = "pluginUri", alias = "pluginURI")]
	pub PluginURI: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
