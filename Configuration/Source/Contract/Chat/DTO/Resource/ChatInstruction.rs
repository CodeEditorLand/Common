//! # Chat::DTO::Resource::ChatInstruction: An instruction file resource

/// An instruction file resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResourceChatInstruction {
	/// The URI of the instruction file.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: String,

	/// The display name.
	pub Name: String,

	/// Optional description.
	pub Description: Option<String>,

	/// Where the resource was loaded from.
	pub Source: String,

	/// Session types for which the instruction is offered.
	pub SessionTypes: Vec<String>,

	/// The contributing extension identifier when `Source` is `extension`.
	#[serde(rename = "extensionId", alias = "extensionID")]
	pub ExtensionID: Option<String>,

	/// The contributing plugin URI when `Source` is `plugin`.
	#[serde(rename = "pluginUri", alias = "pluginURI")]
	pub PluginURI: Option<String>,

	/// The optional apply pattern.
	pub Pattern: Option<String>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
