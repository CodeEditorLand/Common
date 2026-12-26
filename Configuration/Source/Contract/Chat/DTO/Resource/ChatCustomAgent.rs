//! # Chat::DTO::Resource::ChatCustomAgent: A custom chat agent resource

/// A custom chat agent resource.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The URI of the agent file.
	pub URI:String,

	/// The display name.
	pub Name:String,

	/// Optional description.
	pub Description:Option<String>,

	/// Where the resource was loaded from (`local`, `user`, `extension`,
	/// `plugin`, `builtin`).
	pub Source:String,

	/// Session types for which the agent is offered.
	pub SessionTypes:Vec<String>,

	/// The contributing extension identifier when `Source` is `extension`.
	pub ExtensionID:Option<String>,

	/// The contributing plugin URI when `Source` is `plugin`.
	pub PluginURI:Option<String>,

	/// Optional hint describing accepted arguments.
	pub ArgumentHint:Option<String>,

	/// Optional tool restrictions.
	pub Tools:Vec<String>,

	/// Optional model preferences.
	pub Model:Vec<String>,

	/// Whether the agent is shown as invocable.
	pub UserInvocable:bool,

	/// Whether the agent is excluded from model invocation.
	pub DisableModelInvocation:bool,

	/// Whether the agent is enabled.
	pub Enabled:bool,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
