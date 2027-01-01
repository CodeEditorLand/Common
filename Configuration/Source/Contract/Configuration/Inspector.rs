//! # Configuration::Inspector: where a value comes from
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
//!   `InspectConfigurationValue(&self, Key: String, Overrides:
//!   Overrides::DTOOverrides) ->
//!   Result<Option<InspectResult::DTOInspectResult>, Common::Enum>`.
//! - `MUST` report every relevant scope and the effective value in the returned
//!   `InspectResult::DTOInspectResult`.
//! - `MUST` return `None` for a key absent from every source, not an empty
//!   record (mechanism: `Option<InspectResult::DTOInspectResult>` return type).
//! - Refuses an inspection failure with `Common::Enum` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not resolve precedence itself: implementations own the merge and the
//!   settings-editor display; the `Option` type only expresses absence.

/// An abstract service contract for an environment component that can inspect
/// a configuration key to provide details about its value in all relevant
/// scopes (e.g., default, user, workspace) and its final effective value.
///
/// This capability is used to power UIs like the "Settings" editor, which
/// often shows where a particular setting is defined and allows the user to
/// see inherited values.
#[async_trait]
pub trait ConfigurationInspector:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Inspects a configuration key to get its value from all relevant scopes.
	///
	/// # Parameters
	///
	/// * `Key`: The dot-separated configuration key to inspect.
	/// * `Overrides`: A DTO specifying scope overrides (e.g., for a specific
	///   resource or language).
	///
	/// # Returns
	///
	/// A `Result` containing an `Option<InspectResult::DTOInspectResult>`,
	/// which holds the detailed breakdown of the key's values across all
	/// scopes. Returns `None` if the key is not found in any configuration
	/// source.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the environment cannot inspect the key.
	async fn InspectConfigurationValue(
		&self,

		Key: String,

		Overrides: Overrides::DTOOverrides,
	) -> Result<Option<InspectResult::DTOInspectResult>, Common::ErrorCommon>;
}

use async_trait::async_trait;

use super::DTO::{InspectResult, Overrides};
use crate::{Environment, Error::Common};
