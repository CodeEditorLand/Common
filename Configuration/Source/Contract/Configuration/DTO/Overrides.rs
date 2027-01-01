//! # Configuration::DTO::Overrides: resource and language overrides
//!
//! ## Contract
//!
//! - `Struct { Resource: Option<Value>, OverrideIdentifier: Option<String> }`:
//!   scopes a read or an inspection to one resource URI (a serialized
//!   `URIComponents` DTO) and one `[language]` block.
//! - `MUST` deserialize from `camelCase` field names and default both fields to
//!   `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[derive(Default)]`).
//! - `MUST NOT` serialize an absent override: `None` is skipped (mechanism:
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not resolve the overrides: it is a serializable data struct and the
//!   provider owns resolution.

/// A serializable struct for specifying overrides when retrieving or inspecting
/// configuration values.
/// This allows for fetching settings that are specific to a particular resource
/// (like a file URI) or a language (like settings inside a `[rust]` block).
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DTOOverrides {

	/// The resource URI to which the configuration should be scoped.
	/// This is used to resolve resource-specific and folder-specific settings.
	/// The value is a serialized `URIComponents` DTO.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Resource:Option<Value>,

	/// The language identifier for language-specific overrides.
	/// This is used to resolve `[language]` blocks in `settings.json`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub OverrideIdentifier:Option<String>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
