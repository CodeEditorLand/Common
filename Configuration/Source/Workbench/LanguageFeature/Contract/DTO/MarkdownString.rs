//! # LanguageFeature::DTO::MarkdownString: markdown tooltip content
//!
//! ## Contract
//!
//! - `DTOMarkdownString`: serializable markdown string analogous to
//!   `vscode.MarkdownString`, with camelCase wire keys and the pinned renames
//!   `SupportHTML` -> `supportHtml`, `BaseURI` -> `baseUri`, `URIs` -> `uris`.
//! - `MUST NOT` emit an optional field when it is `None` (mechanism:
//!   `skip_serializing_if`).
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct; the renderer owns
//!   sanitization and trust enforcement.

/// A serializable struct that represents a string containing markdown. It can
/// optionally be marked as "trusted" to allow for command links and other
/// active content. This is analogous to `vscode.MarkdownString`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOMarkdownString {
	/// The markdown string content.
	pub Value: String,

	/// Whether this markdown string is trusted. Trusted strings can execute
	/// commands, for example.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub IsTrusted: Option<bool>,

	/// A flag to indicate that this markdown string might contain icons that
	/// need to be rendered using a theme-aware icon font.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub SupportThemeIcons: Option<bool>,

	/// A flag to indicate that this markdown string might contain HTML tags
	/// that need to be rendered.
	#[serde(
		rename = "supportHtml",
		alias = "supportHTML",
		skip_serializing_if = "Option::is_none"
	)]
	pub SupportHTML: Option<bool>,

	/// An optional base URI to resolve relative paths against, especially for
	/// images. Serialized `URIComponents`.
	#[serde(
		rename = "baseUri",
		alias = "baseURI",
		skip_serializing_if = "Option::is_none"
	)]
	pub BaseURI: Option<Value>,

	/// A map of URIs that are allowed to be accessed, for sanitization
	/// purposes.
	#[serde(
		rename = "uris",
		alias = "uRIs",
		skip_serializing_if = "Option::is_none"
	)]
	pub URIs: Option<BBTreeMap<String, Value>>,
}

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
