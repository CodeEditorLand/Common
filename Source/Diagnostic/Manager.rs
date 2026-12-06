//! # Diagnostic::Manager: the diagnostic-collection contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can manage
//! diagnostic collections: set, clear and retrieve the problems reported by an
//! owner against a resource.
//!
//! ## Why it exists
//!
//! Diagnostics are owned by a source and keyed by a resource URI. One contract
//! names that pair, so the problem panel, the linter and the host agree on what
//! "clear this owner" means.
//!
//! ## What it refuses
//!
//! - A per-diagnostic edit: an owner replaces its whole set in one call.
//! - A renamed owner: the identifier the reporter chose is the one it clears.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can manage
/// diagnostic collections.
///
/// Diagnostics are problems detected in the workspace, such as compiler errors
/// or linter warnings. They are typically owned by a source (e.g., a
/// "typescript-linter") and associated with specific resource URIs.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Sets or updates diagnostics for multiple resources from a specific
	/// owner.
	///
	/// # Parameters
	/// * `Owner`: A string identifying the source of the diagnostics (e.g.,
	///   "cocoon-diag-0-typescript").
	/// * `EntriesDTOValue`: A `serde_json::Value` that deserializes into an
	///   array of tuples. Each tuple has the shape `[URIComponentsDTO,
	///   Option<Vec<MarkerDataDTO>>]`. To clear diagnostics for a resource,
	///   provide `None` or an empty vector for its entry.
	async fn SetDiagnostics(
		&self,

		Owner:String,

		EntriesDTOValue:Value,
	) -> Result<(), Common::Enum>;

	/// Clears all diagnostics that were previously reported by a specific
	/// owner.
	///
	/// # Parameters
	/// * `Owner`: The identifier of the diagnostic source to clear.
	async fn ClearDiagnostics(&self, Owner:String) -> Result<(), Common::Enum>;

	/// Retrieves all diagnostics currently in the system, with an option to
	/// filter by a specific resource URI.
	///
	/// # Parameters
	/// * `ResourceURIFilterOption`: An optional `serde_json::Value`
	///   representing a `URIComponents` DTO. If `Some`, only diagnostics for
	///   that specific URI are returned. If `None`, all diagnostics are
	///   returned.
	///
	/// # Returns
	/// A `serde_json::Value` representing an array of tuples:
	/// `Vec<[URIComponentsDTO, Vec<MarkerDataDTO>]>`.
	async fn GetAllDiagnostics(
		&self,

		ResourceURIFilterOption:Option<Value>,
	) -> Result<Value, Common::Enum>;
}
