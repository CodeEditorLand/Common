//! # Document::Provider: the document-lifecycle contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
//!   `OpenDocument`, `SaveDocument`, `SaveDocumentAs`, `SaveAllDocuments` and
//!   `ApplyDocumentChanges`; each returns `Result<_, Common::Enum>`.
//! - `MUST` use the `URL` returned by `OpenDocument` as the document's key:
//!   `SaveDocument`, `SaveDocumentAs` and `ApplyDocumentChanges` accept that
//!   `URL` (mechanism: shared `URL` parameter type).
//! - `MUST NOT` hold a second copy of a document: the trait exposes no clone or
//!   store operation (mechanism: surface).
//! - `OnDidOpenDocument`, `OnDidCloseDocument`, `OnDidChangeDocument`,
//!   `OnWillSaveDocument` and `OnDidSaveDocument` are provided subscriptions
//!   defaulting to `Common::Enum::NotImplemented`.
//! - Refuses a failed document operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not prescribe storage, dirty tracking or how untitled documents are
//!   named; implementations own them.
//! - Does not display a save prompt itself: `SaveDocumentAs` with `None` and
//!   `SaveAllDocuments` with `IncludeUntitled` delegate prompting to the
//!   implementation.
//! - Does not deliver event payloads itself: the `OnDid*`/`OnWillSaveDocument`
//!   subscriptions record a listener handle (Mountain records it in the
//!   reserved `SubscriptionProvider` registry, which is bookkeeping only) and
//!   event delivery is out-of-band through the Sky event channel and the
//!   extension host proxies.

/// An abstract service contract for an environment component that can manage
/// the lifecycle and content of text documents.
///
/// The host owns the single source of truth for open documents and synchronizes
/// their state with the extension host.
#[async_trait]
pub trait DocumentProviderTrait:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Opens an existing document from a URI or creates a new untitled document
	/// with initial content.
	///
	/// # Parameters
	/// * `URIComponentsDTO`: A DTO representing the URI of the document to
	///   open.
	/// * `LanguageIdentifier`: An optional language ID, typically for new
	///   documents.
	/// * `Content`: Optional initial content for a new, untitled document.
	///
	/// # Returns
	/// A `Result` containing the canonical `URL` of the opened document.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the document cannot be opened.
	async fn OpenDocument(
		&self,

		URIComponentsDTO: Value,

		LanguageIdentifier: Option<String>,

		Content: Option<String>,
	) -> Result<Url, Common::ErrorCommon>;

	/// Saves the document at the given URI to disk.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the document cannot be saved.
	async fn SaveDocument(&self, URI: Url)
	-> Result<bool, Common::ErrorCommon>;

	/// Saves the document currently identified by `OriginalURI` to a new
	/// location. If `NewTargetURI` is `None`, the user should be prompted to
	/// select a location.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the document cannot be saved as a new
	/// document.
	async fn SaveDocumentAs(
		&self,

		OriginalURI: Url,

		NewTargetURI: Option<Url>,
	) -> Result<Option<Url>, Common::ErrorCommon>;

	/// Saves all currently "dirty" (modified) documents.
	///
	/// # Parameters
	/// * `IncludeUntitled`: If `true`, also attempts to save untitled
	///   documents, which will typically trigger a "Save As" dialog for each.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the save-all operation cannot complete.
	async fn SaveAllDocuments(
		&self,

		IncludeUntitled: bool,
	) -> Result<Vec<bool>, Common::ErrorCommon>;

	/// Applies a collection of content changes to the document at the given
	/// URI. This is the primary method for handling edits from the extension
	/// host.
	///
	/// # Parameters
	/// * `URI`: The URI of the document to modify.
	/// * `NewVersionIdentifier`: The new version ID of the document after the
	///   change.
	/// * `ChangesDTOCollection`: A DTO representing the set of text changes to
	///   apply.
	/// * `IsDirtyAfterChange`: A flag indicating the document's dirty state
	///   after the change.
	/// * `IsUndoing`: A flag indicating if this change is part of an "undo"
	///   operation.
	/// * `IsRedoing`: A flag indicating if this change is part of a "redo"
	///   operation.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the changes cannot be applied.
	async fn ApplyDocumentChanges(
		&self,

		URI: Url,

		NewVersionIdentifier: i64,

		ChangesDTOCollection: Value,

		IsDirtyAfterChange: bool,

		IsUndoing: bool,

		IsRedoing: bool,
	) -> Result<(), Common::ErrorCommon>;

	/// Subscribes to `workspace.onDidOpenTextDocument` for `ListenerHandle`.
	async fn OnDidOpenDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Document::OnDidOpenDocument".to_string(),
		})
	}

	/// Subscribes to `workspace.onDidCloseTextDocument` for `ListenerHandle`.
	async fn OnDidCloseDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Document::OnDidCloseDocument".to_string(),
		})
	}

	/// Subscribes to `workspace.onDidChangeTextDocument` for
	/// `ListenerHandle`.
	async fn OnDidChangeDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Document::OnDidChangeDocument".to_string(),
		})
	}

	/// Subscribes to `workspace.onWillSaveTextDocument` for `ListenerHandle`.
	async fn OnWillSaveDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Document::OnWillSaveDocument".to_string(),
		})
	}

	/// Subscribes to `workspace.onDidSaveTextDocument` for `ListenerHandle`.
	async fn OnDidSaveDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Document::OnDidSaveDocument".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};
