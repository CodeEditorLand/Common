//! # Configuration::Provider: read and write configuration
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
//!   `GetConfigurationValue(&self, Section: Option<String>, Overrides:
//!   Overrides::DTOOverrides) -> Result<Value, Common::Enum>` and
//!   `UpdateConfigurationValue(&self, Key: String, ValueToSet: Value, Target:
//!   Target::Enum, Overrides: Overrides::DTOOverrides, ScopeToLanguage:
//!   Option<bool>) -> Result<(), Common::Enum>`.
//! - `MUST` return the final merged value across all sources for a read, not a
//!   single source (mechanism: the read takes only a section and overrides,
//!   with no source selector).
//! - `MUST` name the write scope with `Target::Enum`, never a guessed target
//!   (mechanism: `Target` parameter type).
//! - Refuses a failed read or write with `Common::Enum` (mechanism: `Result`).
//! - `OnDidChangeConfiguration` is a provided subscription defaulting to
//!   `Common::Enum::NotImplemented`.
//!
//! ## Limits
//!
//! - Does not prescribe the merge order, storage format or write mechanism:
//!   implementations own them.
//! - Does not parse `Overrides` or serialize the target; callers decode them
//!   before calling.
//! - Does not deliver event payloads itself: `OnDidChangeConfiguration` records
//!   a listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and event
//!   delivery is out-of-band through the Sky event channel and the extension
//!   host proxy.

/// An abstract service contract for an environment component that can provide
/// the final, merged configuration values and handle requests to update those
/// values in their persistent storage (e.g., `settings.json` files).
#[async_trait]
pub trait ConfigurationProvider:
	Environment::RuntimeEnvironment + Send + Sync {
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
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the environment cannot read the
	/// configuration.
	async fn GetConfigurationValue(
		&self,

		Section: Option<String>,

		Overrides: Overrides::DTOOverrides,
	) -> Result<Value, Common::ErrorCommon>;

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
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the environment cannot write the
	/// configuration.
	async fn UpdateConfigurationValue(
		&self,

		Key: String,

		ValueToSet: Value,

		Target: Target::Enum,

		Overrides: Overrides::DTOOverrides,

		ScopeToLanguage: Option<bool>,
	) -> Result<(), Common::ErrorCommon>;

	/// Subscribes to `workspace.onDidChangeConfiguration` for
	/// `ListenerHandle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire configuration-change events.
	async fn OnDidChangeConfiguration(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Configuration::OnDidChangeConfiguration".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;

use super::DTO::{Overrides, Target};
use crate::{Environment, Error::Common};
