//! # Chat::DTO::Resource::ChatSkill: A skill resource

/// A skill resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResourceChatSkill {
	/// The URI of the skill file.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: String,

	/// The display name.
	pub Name: String,

	/// Optional description.
	pub Description: Option<String>,

	/// Where the resource was loaded from.
	pub Source: String,

	/// Session types for which the skill is offered.
	pub SessionTypes: Vec<String>,

	/// The contributing extension identifier when `Source` is `extension`.
	#[serde(rename = "extensionId", alias = "extensionID")]
	pub ExtensionID: Option<String>,

	/// The contributing plugin URI when `Source` is `plugin`.
	#[serde(rename = "pluginUri", alias = "pluginURI")]
	pub PluginURI: Option<String>,

	/// Whether the skill is shown as invocable.
	pub UserInvocable: Option<bool>,

	/// Whether the skill is excluded from model invocation.
	pub DisableModelInvocation: bool,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
