//! # Notebook: the notebook-document and notebook-provider contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the `notebooks`
//!   namespace surface: `OpenNotebookDocument`, `SaveNotebookDocument`,
//!   `ApplyNotebookDocumentChanges`, `RegisterNotebookSerializer`,
//!   `RegisterNotebookController`, `RegisterNotebookRenderer`,
//!   `RegisterNotebookCellStatusBarItemProvider`,
//!   `RegisterNotebookKernelSourceActionProvider` and
//!   `CreateRendererMessaging`.
//! - `GetNotebookDocuments`, `GetNotebookDocument`, `OnDidOpenNotebookDocument`,
//!   `OnDidChangeNotebookDocument`, `OnDidSaveNotebookDocument`,
//!   `OnDidCloseNotebookDocument` and
//!   `OnDidChangeNotebookCellExecutionState` are provided methods with honest
//!   empty/absent defaults or `Common::Enum::NotImplemented`.
//! - `MUST` return the canonical `Url` of an opened notebook and `Ok(false)`
//!   for a save that did not complete (mechanism: `Result`).
//! - `MUST` identify a notebook by `Url` and a provider by the handle the
//!   extension host assigned (mechanism: shared parameter types).
//! - Refuses a failed notebook operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not execute cells, own kernel state or serialize notebooks: the
//!   extension host and the kernel providers own those.
//! - Does not deliver event payloads itself: the `OnDid*` subscriptions record
//!   a listener handle and delivery crosses the Sky event channel.
//! - Does not cover notebook cell execution APIs beyond controller
//!   registration.

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};

/// Data transfer objects for the notebook surface.
pub mod DTO;

/// The `notebooks` namespace contract for an environment component: notebook
/// document lifecycle and notebook provider registration.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Opens a notebook document and returns its canonical `Url`.
	async fn OpenNotebookDocument(
		&self,

		URI:Url,

		Options:Option<Value>,
	) -> Result<Url, Common::Enum>;

	/// Saves the notebook at `URI` and reports whether the save completed.
	async fn SaveNotebookDocument(
		&self,

		URI:Url,
	) -> Result<bool, Common::Enum>;

	/// Applies a batch of notebook document changes.
	async fn ApplyNotebookDocumentChanges(
		&self,

		URI:Url,

		Version:i64,

		Changes:Value,
	) -> Result<(), Common::Enum>;

	/// Registers a notebook serializer for `NotebookType`.
	async fn RegisterNotebookSerializer(
		&self,

		NotebookType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Common::Enum>;

	/// Registers a notebook controller for `NotebookType`.
	async fn RegisterNotebookController(
		&self,

		NotebookType:String,

		ControllerID:String,

		Label:String,
	) -> Result<(), Common::Enum>;

	/// Registers a notebook output renderer.
	async fn RegisterNotebookRenderer(
		&self,

		RendererID:String,

		Options:Value,
	) -> Result<(), Common::Enum>;

	/// Registers a notebook cell status-bar item provider.
	async fn RegisterNotebookCellStatusBarItemProvider(
		&self,

		NotebookType:String,

		ProviderHandle:u32,
	) -> Result<(), Common::Enum>;

	/// Registers a notebook kernel source-action provider.
	async fn RegisterNotebookKernelSourceActionProvider(
		&self,

		NotebookType:String,

		ProviderHandle:u32,
	) -> Result<(), Common::Enum>;

	/// Creates renderer messaging for `RendererID` and returns its handle.
	async fn CreateRendererMessaging(
		&self,

		RendererID:String,
	) -> Result<u32, Common::Enum>;

	/// Returns every open notebook document.
	async fn GetNotebookDocuments(
		&self,
	) -> Result<Vec<DTO::NotebookDocument>, Common::Enum> {
		Ok(Vec::new())
	}

	/// Returns the notebook document at `URI`, or `None`.
	async fn GetNotebookDocument(
		&self,

		URI:Url,
	) -> Result<Option<DTO::NotebookDocument>, Common::Enum> {
		let _ = URI;

		Ok(None)
	}

	/// Subscribes to `notebooks.onDidOpenNotebookDocument` for
	/// `ListenerHandle`.
	async fn OnDidOpenNotebookDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Notebook::OnDidOpenNotebookDocument".to_string(),
		})
	}

	/// Subscribes to `notebooks.onDidChangeNotebookDocument` for
	/// `ListenerHandle`.
	async fn OnDidChangeNotebookDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Notebook::OnDidChangeNotebookDocument".to_string(),
		})
	}

	/// Subscribes to `notebooks.onWillSaveNotebookDocument` for
	/// `ListenerHandle`.
	async fn OnWillSaveNotebookDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Notebook::OnWillSaveNotebookDocument".to_string(),
		})
	}

	/// Subscribes to `notebooks.onDidSaveNotebookDocument` for
	/// `ListenerHandle`.
	async fn OnDidSaveNotebookDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Notebook::OnDidSaveNotebookDocument".to_string(),
		})
	}

	/// Subscribes to `notebooks.onDidCloseNotebookDocument` for
	/// `ListenerHandle`.
	async fn OnDidCloseNotebookDocument(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Notebook::OnDidCloseNotebookDocument".to_string(),
		})
	}

	/// Subscribes to notebook cell execution-state changes for
	/// `ListenerHandle`.
	async fn OnDidChangeNotebookCellExecutionState(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Notebook::OnDidChangeNotebookCellExecutionState"
				.to_string(),
		})
	}
}
