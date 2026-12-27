//! # SourceControlManagement::DTO::Provider: one provider's metadata
//!
//! ## Contract
//!
//! - `Struct`: the serializable metadata of one registered provider: `Handle`,
//!   `Identifier`, `Label`, optional `RootURI`, `ParentHandle`, `IconPath`,
//!   `InputBoxDocumentURI`, `Count`, `CommitTemplate`, `AcceptInputCommand` and
//!   `InputBox`.
//! - `MUST` serialize `RootURI` as `rootUri` and `InputBoxDocumentURI` as
//!   `inputBoxDocumentUri`, and omit every optional field when it is `None`
//!   (mechanism: `#[serde(rename = "rootUri")]`, `#[serde(rename =
//!   "inputBoxDocumentUri")]` and `#[serde(skip_serializing_if =
//!   "Option::is_none")]`).
//! - `MUST` default `Identifier` to an empty string when the wire omits it
//!   (mechanism: `#[serde(default)]`).
//!
//! ## Limits
//!
//! - Does not validate the handle, identifier, label or URI: the SCM provider
//!   owns validation.

/// The metadata of one registered provider.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The host-assigned handle that identifies this provider.
	pub Handle:u32,

	/// The provider id ("git", "github", "hg", ...). Used as the
	/// `scmID` field on the `sky://scm/register` event payload so
	/// replay-on-late-listener (Sky boot race) can re-emit with
	/// the original id Cocoon's `SCMShimRegistry` keys against.
	/// Defaults to empty for backwards-compat with old DTOs.
	#[serde(default)]
	pub Identifier:String,

	/// The human-readable label for this provider (e.g., "Git").
	pub Label:String,

	/// The root URI of the repository this provider is managing. Serialized
	/// `URIComponents`.
	#[serde(rename = "rootUri", alias = "rootURI")]
	pub RootURI:Option<Value>,

	/// The handle of the parent provider for a nested repository (for example
	/// a git submodule). Omitted when the provider has no parent.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub ParentHandle:Option<u32>,

	/// The provider icon (`IconPathDto`: a `UriComponents`, a
	/// `{ light, dark }` URI pair or a `ThemeIcon`). Opaque JSON, carried so
	/// boot-time replay keeps the icon the extension registered.
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub IconPath:Option<Value>,

	/// The URI of the text model backing the provider's input box
	/// (`UriComponents`). Serialized `inputBoxDocumentUri`.
	#[serde(
		rename = "inputBoxDocumentUri",
		alias = "inputBoxDocumentURI",
		default,
		skip_serializing_if = "Option::is_none"
	)]
	pub InputBoxDocumentURI:Option<Value>,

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

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::SourceControlManagement::DTO::InputBox;
