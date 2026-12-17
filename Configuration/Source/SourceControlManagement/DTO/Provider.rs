//! # SourceControlManagement::DTO::Provider: one provider's metadata
//!
//! ## What this is
//!
//! The serializable metadata for a registered source control provider: handle,
//! identifier, label, optional root URI, badge count, commit template,
//! accept-input command and input box state.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the SCM provider
//!   owns validation.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::SourceControlManagement::DTO::InputBox;

/// The metadata of one registered provider.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	pub Handle:u32,

	/// The provider id ("git", "github", "hg", ...). Used as the
	/// `scmID` field on the `sky://scm/register` event payload so
	/// replay-on-late-listener (Sky boot race) can re-emit with
	/// the original id Cocoon's `SCMShimRegistry` keys against.
	/// Defaults to empty for backwards-compat with old DTOs.
	#[serde(default)]
	pub Identifier:String,

	pub Label:String,

	/// The root URI of the repository this provider is managing. Serialized
	/// `URIComponents`.
	#[serde(rename = "rootUri")]
	pub RootURI:Option<Value>,

	/// An optional count of changed resources, often displayed as a badge.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Count:Option<u32>,

	/// The template for the commit message input box.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CommitTemplate:Option<String>,

	/// The command executed when the user accepts the SCM input box (e.g.
	/// Ctrl+Enter).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub AcceptInputCommand:Option<Value>,

	/// The state of the source control input box (commit message area).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub InputBox:Option<InputBox::Struct>,
}
