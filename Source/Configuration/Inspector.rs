//! # Configuration::Inspector: where a value comes from
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can inspect
//! a configuration key and report its value in every relevant scope together
//! with the effective result.
//!
//! ## Why it exists
//!
//! The settings editor must show where a value is defined, not only what it
//! resolves to. One contract answers that question, so the UI never re-derives
//! precedence.
//!
//! ## What it refuses
//!
//! - An invented default: an unknown key is `None`, not an empty record.
//!
//! Exports: `Trait`.

use async_trait::async_trait;

use super::DTO::{InspectResult, Overrides};
use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can inspect
/// a configuration key to provide details about its value in all relevant
/// scopes (e.g., default, user, workspace) and its final effective value.
///
/// This capability is used to power UIs like the "Settings" editor, which
/// often shows where a particular setting is defined and allows the user to
/// see inherited values.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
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
	/// A `Result` containing an `Option<InspectResult::Struct>`, which holds
	/// the detailed breakdown of the key's values across all scopes. Returns
	/// `None` if the key is not found in any configuration source.
	async fn InspectConfigurationValue(
		&self,

		Key:String,

		Overrides:Overrides::Struct,
	) -> Result<Option<InspectResult::Struct>, Common::Enum>;
}
