//! # Chat::DTO::Resource::ChatSlashCommand: A slash-command resource

/// A slash-command resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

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

use serde::{Deserialize, Serialize};

use serde_json::Value;
