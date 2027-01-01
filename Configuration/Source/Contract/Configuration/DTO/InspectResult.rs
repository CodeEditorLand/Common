//! # Configuration::DTO::InspectResult: one key across every scope
//!
//! ## Contract
//!
//! - `DTOInspectResult` is the per-scope breakdown of one key: `DefaultValue`,
//!   `UserValue`, `UserLocalValue`, `UserRemoteValue`, `WorkSpaceValue`,
//!   `WorkSpaceFolderValue`, `MemoryValue`, `PolicyValue`, `EffectiveValue`,
//!   the matching `*LanguageValue` fields and optional `LanguageIdentifiers`.
//! - `MUST` deserialize from `camelCase` field names and default every field to
//!   `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[derive(Default)]`).
//!
//! ## Limits
//!
//! - Does not resolve a value or decide precedence: it is a serializable data
//!   struct and the inspector owns resolution.
//! - Does not guarantee that a non-`None` scope wins: `EffectiveValue` is
//!   whatever the inspector merged.

/// A serializable struct that represents the detailed breakdown of a
/// configuration value from all possible sources.
///
/// Returned by `Configuration::Inspect::Fn` and used by UI components like the
/// Settings editor to show where a value is inherited from, what the default
/// is, and what the final effective value is.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DTOInspectResult {
	/// The value from the default configuration.
	pub DefaultValue: Option<Value>,

	/// The value from the user (global) settings.
	pub UserValue: Option<Value>,

	/// The value from the local (un-synced) user settings.
	pub UserLocalValue: Option<Value>,

	/// The value from the remote user settings (if applicable).
	pub UserRemoteValue: Option<Value>,

	/// The value from the workspace settings.
	pub WorkSpaceValue: Option<Value>,

	/// The value from a specific workspace folder's settings.
	pub WorkSpaceFolderValue: Option<Value>,

	/// The value from the in-memory configuration.
	pub MemoryValue: Option<Value>,

	/// The value from the policy-enforced configuration.
	pub PolicyValue: Option<Value>,

	/// The final, effective value after all scopes have been merged.
	pub EffectiveValue: Option<Value>,

	/// The default value for the language named by the override.
	pub DefaultLanguageValue: Option<Value>,

	/// The user (global) value for the language named by the override.
	pub UserLanguageValue: Option<Value>,

	/// The local (un-synced) user value for the language named by the
	/// override.
	pub UserLocalLanguageValue: Option<Value>,

	/// The remote user value for the language named by the override.
	pub UserRemoteLanguageValue: Option<Value>,

	/// The workspace value for the language named by the override.
	pub WorkSpaceLanguageValue: Option<Value>,

	/// The workspace-folder value for the language named by the override.
	pub WorkSpaceFolderLanguageValue: Option<Value>,

	/// The in-memory value for the language named by the override.
	pub MemoryLanguageValue: Option<Value>,

	/// The policy-enforced value for the language named by the override.
	pub PolicyLanguageValue: Option<Value>,

	/// A list of language identifiers for which language-specific values were
	/// found during the inspection.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub LanguageIdentifiers: Option<Vec<String>>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
