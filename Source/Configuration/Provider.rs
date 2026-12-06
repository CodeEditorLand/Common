//! # Configuration::Provider: read and write configuration
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can provide
//! the final, merged configuration values and write a value at a target scope.
//!
//! ## Why it exists
//!
//! A configuration value has several sources (default, user, workspace,
//! language) and one effective answer. One contract owns the merge order and
//! the write, so no caller re-implements precedence.
//!
//! ## What it refuses
//!
//! - A single-source read: the answer is always the merged value.
//! - A guessed target: a write names its `Target` scope.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use super::DTO::{Overrides, Target};
use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can provide
/// the final, merged configuration values and handle requests to update those
/// values in their persistent storage (e.g., `settings.json` files).
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Retrieves a configuration value for a given section or key, applying
	/// specified overrides.
	///
	/// Returns the final, effective value after merging all configuration
	/// sources (e.g., default, user, workspace) in the correct order of
	/// precedence.
	///
	/// # Parameters
	///
	/// * `Section`: An optional, dot-separated key to a specific configuration
	///   section. If `None`, the entire configuration object should be
	///   returned.
	/// * `Overrides`: A DTO specifying scope overrides (e.g., for a specific
	///   resource or language).
	///
	/// # Returns
	///
	/// A `Result` containing the requested configuration as a
	/// `serde_json::Value`.
	async fn GetConfigurationValue(
		&self,

		Section:Option<String>,

		Overrides:Overrides::Struct,
	) -> Result<Value, Common::Enum>;

	/// Updates a configuration value at a specific key and target scope.
	///
	/// # Parameters
	///
	/// * `Key`: The dot-separated configuration key to update.
	/// * `ValueToSet`: The new `serde_json::Value` to set for the key.
	/// * `Target`: The target-scope enum specifying which scope to write to
	///   (e.g., User, Workspace).
	/// * `Overrides`: A DTO for scope overrides.
	/// * `ScopeToLanguage`: An optional flag related to language-specific
	///   settings.
	async fn UpdateConfigurationValue(
		&self,

		Key:String,

		ValueToSet:Value,

		Target:Target::Enum,

		Overrides:Overrides::Struct,

		ScopeToLanguage:Option<bool>,
	) -> Result<(), Common::Enum>;
}
