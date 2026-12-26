//! # Diagnostic::Manager: the diagnostic-collection contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares `SetDiagnostics(&self,
//!   Owner: String, EntriesDTOValue: Value) -> Result<(), Common::Enum>`,
//!   `ClearDiagnostics(&self, Owner: String) -> Result<(), Common::Enum>` and
//!   `GetAllDiagnostics(&self, ResourceURIFilterOption: Option<Value>) ->
//!   Result<Value, Common::Enum>`.
//! - `MUST` key diagnostics by the owner string the reporter chose:
//!   `SetDiagnostics` and `ClearDiagnostics` take only `Owner` (mechanism:
//!   signature).
//! - `MUST NOT` expose a per-marker edit: `SetDiagnostics` takes an entry list
//!   and `ClearDiagnostics` takes only `Owner` (mechanism: signature).
//! - `CreateDiagnosticCollection`, `DisposeDiagnosticCollection`,
//!   `GetDiagnosticCollection`, `GetDiagnosticCollections` and
//!   `OnDidChangeDiagnostics` cover the collection surface with honest
//!   defaults: absent reads return `Ok(None)`/`Ok(Vec::new())` and unwired
//!   operations return `Common::Enum::NotImplemented`.
//! - Refuses a failed operation with `Common::Enum` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate the JSON entry shape at the type level:
//!   `EntriesDTOValue` and the result are `serde_json::Value`; the
//!   implementation owns decoding.
//! - Does not prescribe storage or ordering for the returned entries.
//! - Does not deliver event payloads itself: `OnDidChangeDiagnostics` records a
//!   listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band through the Sky event channel.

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
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the entries cannot be stored.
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
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the owner's diagnostics cannot be cleared.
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
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the diagnostics cannot be read.
	async fn GetAllDiagnostics(
		&self,

		ResourceURIFilterOption:Option<Value>,
	) -> Result<Value, Common::Enum>;

	/// Creates a named diagnostic collection and returns its handle.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire named collections.
	async fn CreateDiagnosticCollection(
		&self,

		Name:String,
	) -> Result<u32, Common::Enum> {
		let _ = Name;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Diagnostic::CreateDiagnosticCollection".to_string(),
		})
	}

	/// Disposes the diagnostic collection identified by `Handle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire named collections.
	async fn DisposeDiagnosticCollection(
		&self,

		Handle:u32,
	) -> Result<(), Common::Enum> {
		let _ = Handle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Diagnostic::DisposeDiagnosticCollection".to_string(),
		})
	}

	/// Returns the diagnostic collection identified by `Handle`, or `None`.
	async fn GetDiagnosticCollection(
		&self,

		Handle:u32,
	) -> Result<Option<DTO::DiagnosticCollection::Struct>, Common::Enum> {
		let _ = Handle;

		Ok(None)
	}

	/// Returns every diagnostic collection.
	async fn GetDiagnosticCollections(
		&self,
	) -> Result<Vec<DTO::DiagnosticCollection::Struct>, Common::Enum> {
		Ok(Vec::new())
	}

	/// Subscribes to `languages.onDidChangeDiagnostics` for `ListenerHandle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire diagnostic-change events.
	async fn OnDidChangeDiagnostics(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Diagnostic::OnDidChangeDiagnostics".to_string(),
		})
	}
}

use async_trait::async_trait;

use serde_json::Value;

use super::DTO;

use crate::{Environment, Error::Common};
