//! # Configuration::DTO::Overrides: resource and language overrides
//!
//! ## What this is
//!
//! The serializable overrides DTO for configuration reads and inspections: an
//! optional resource URI and an optional language identifier, used to resolve
//! resource-specific settings and `[language]` blocks.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the provider owns
//!   resolution.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A serializable struct for specifying overrides when retrieving or inspecting
/// configuration values.
/// This allows for fetching settings that are specific to a particular resource
/// (like a file URI) or a language (like settings inside a `[rust]` block).
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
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
