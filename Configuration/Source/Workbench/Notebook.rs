//! # Notebook: the notebook-document and notebook-provider contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the
//!   `notebooks` namespace surface: `OpenNotebookDocument`,
//!   `SaveNotebookDocument`, `ApplyNotebookDocumentChanges`,
//!   `RegisterNotebookSerializer`, `RegisterNotebookController`,
//!   `RegisterNotebookRenderer`, `RegisterNotebookCellStatusBarItemProvider`,
//!   `RegisterNotebookKernelSourceActionProvider` and
//!   `CreateRendererMessaging`.
//! - `GetNotebookDocuments`, `GetNotebookDocument`,
//!   `OnDidOpenNotebookDocument`, `OnDidChangeNotebookDocument`,
//!   `OnDidSaveNotebookDocument`, `OnDidCloseNotebookDocument` and
//!   `OnDidChangeNotebookCellExecutionState`, `SearchInNotebooks`,
//!   `ExecuteCells` and `CancelCells` are provided methods with honest
//!   empty/absent defaults or `Common::Enum::NotImplemented`.
//! - `MUST` return the canonical `URL` of an opened notebook and `Ok(false)`
//!   for a save that did not complete (mechanism: `Result`).
//! - `MUST` identify a notebook by `URL` and a provider by the handle the
//!   extension host assigned (mechanism: shared parameter types).
//! - Refuses a failed notebook operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not execute cells, own kernel state or serialize notebooks: the
//!   extension host and the kernel providers own those.
//! - Does not deliver event payloads itself: the `OnDid*` subscriptions record
//!   a listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band through the Sky event channel.
//! - `SearchInNotebooks`, `ExecuteCells` and `CancelCells` default to
//!   `NotImplemented`; Mountain overrides them by forwarding to the extension
//!   host's `$searchInNotebooks`, `$executeCells` and `$cancelCells` routes.

/// Data transfer objects for the notebook surface.
pub mod DTO;

/// The `notebooks` namespace contract for an environment component: notebook
/// document lifecycle and notebook provider registration.
#[async_trait]
pub trait WorkbenchNotebook:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Opens a notebook document and returns its canonical `URL`.
	async fn OpenNotebookDocument(
		&self,

		URI: Url,

		Options: Option<Value>,
	) -> Result<Url, Common::ErrorCommon>;

	/// Saves the notebook at `URI` and reports whether the save completed.
	async fn SaveNotebookDocument(
		&self,

		URI: Url,
	) -> Result<bool, Common::ErrorCommon>;

	/// Applies a batch of notebook document changes.
	async fn ApplyNotebookDocumentChanges(
		&self,

		URI: Url,

		Version: i64,

		Changes: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Registers a notebook serializer for `NotebookType`.
	async fn RegisterNotebookSerializer(
		&self,

		NotebookType: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Common::ErrorCommon>;

	/// Registers a notebook controller for `NotebookType`.
	async fn RegisterNotebookController(
		&self,

		NotebookType: String,

		ControllerID: String,

		Label: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Registers a notebook output renderer.
	async fn RegisterNotebookRenderer(
		&self,

		RendererID: String,

		Options: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Registers a notebook cell status-bar item provider.
	async fn RegisterNotebookCellStatusBarItemProvider(
		&self,

		NotebookType: String,

		ProviderHandle: u32,
	) -> Result<(), Common::ErrorCommon>;

	/// Registers a notebook kernel source-action provider.
	async fn RegisterNotebookKernelSourceActionProvider(
		&self,

		NotebookType: String,

		ProviderHandle: u32,
	) -> Result<(), Common::ErrorCommon>;

	/// Creates renderer messaging for `RendererID` and returns its handle.
	async fn CreateRendererMessaging(
		&self,

		RendererID: String,
	) -> Result<u32, Common::ErrorCommon>;

	/// Returns every open notebook document.
	async fn GetNotebookDocuments(
		&self,
	) -> Result<
		Vec<DTO::Document::NotebookDocument::DocumentNotebookDocument>,
		Common::ErrorCommon,
	> {
		Ok(Vec::new())
	}

	/// Returns the notebook document at `URI`, or `None`.
	async fn GetNotebookDocument(
		&self,

		URI: Url,
	) -> Result<
		Option<DTO::Document::NotebookDocument::DocumentNotebookDocument>,
		Common::ErrorCommon,
	> {
		let _ = URI;

		Ok(None)
	}

	/// Subscribes to `notebooks.onDidOpenNotebookDocument` for
	/// `ListenerHandle`.
	async fn OnDidOpenNotebookDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Notebook::OnDidOpenNotebookDocument".to_string(),
		})
	}

	/// Subscribes to `notebooks.onDidChangeNotebookDocument` for
	/// `ListenerHandle`.
	async fn OnDidChangeNotebookDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Notebook::OnDidChangeNotebookDocument".to_string(),
		})
	}

	/// Subscribes to `notebooks.onWillSaveNotebookDocument` for
	/// `ListenerHandle`.
	async fn OnWillSaveNotebookDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Notebook::OnWillSaveNotebookDocument".to_string(),
		})
	}

	/// Subscribes to `notebooks.onDidSaveNotebookDocument` for
	/// `ListenerHandle`.
	async fn OnDidSaveNotebookDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Notebook::OnDidSaveNotebookDocument".to_string(),
		})
	}

	/// Subscribes to `notebooks.onDidCloseNotebookDocument` for
	/// `ListenerHandle`.
	async fn OnDidCloseNotebookDocument(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Notebook::OnDidCloseNotebookDocument".to_string(),
		})
	}

	/// Subscribes to notebook cell execution-state changes for
	/// `ListenerHandle`.
	async fn OnDidChangeNotebookCellExecutionState(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Notebook::OnDidChangeNotebookCellExecutionState"
				.to_string(),
		})
	}

	/// Searches the notebook provider identified by `Handle` and returns the
	/// ext host's opaque search reply.
	async fn SearchInNotebooks(
		&self,

		Handle: u32,

		TextQuery: Value,

		ViewTypeFileTargets: Value,

		OtherViewTypeFileTargets: Value,
	) -> Result<Value, Common::ErrorCommon> {
		let _ =
			(Handle, TextQuery, ViewTypeFileTargets, OtherViewTypeFileTargets);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Notebook::SearchInNotebooks".to_string(),
		})
	}

	/// Executes `CellHandles` in the notebook owned by `KernelHandle`.
	async fn ExecuteCells(
		&self,

		KernelHandle: u32,

		NotebookURI: String,

		CellHandles: Vec<Value>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (KernelHandle, NotebookURI, CellHandles);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Notebook::ExecuteCells".to_string(),
		})
	}

	/// Cancels `CellHandles` in the notebook owned by `KernelHandle`.
	async fn CancelCells(
		&self,

		KernelHandle: u32,

		NotebookURI: String,

		CellHandles: Vec<Value>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (KernelHandle, NotebookURI, CellHandles);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Notebook::CancelCells".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};
