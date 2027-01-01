//! # CustomEditor: the custom-editor contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
//!   `RegisterCustomEditorProvider(&self, ViewType: String, OptionsValue:
//!   Value) -> Result<(), Common::Enum>`,
//!   `UnregisterCustomEditorProvider(&self, ViewType: String) -> Result<(),
//!   Common::Enum>`, `OnSaveCustomDocument(&self, ViewType: String,
//!   ResourceURI: URL) -> Result<(), Common::Enum>` and
//!   `ResolveCustomEditor(&self, ViewType: String, ResourceURI: URL,
//!   WebviewPanelHandle: String) -> Result<(), Common::Enum>`.
//! - `MUST` key a provider and its callbacks by the `ViewType` it registered
//!   with (mechanism: every method takes `ViewType: String`).
//! - `MUST NOT` name a concrete host: the contract depends only on
//!   `Environment::RuntimeEnvironment` (mechanism: trait bound).
//! - Refuses a failed operation with `Common::Enum` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not implement registration, storage or resolution, and does not
//!   validate `OptionsValue` or URI ownership; implementations own them.

/// An abstract service contract for an environment component that can manage
/// the registration and resolution of custom, Webview-based editors.
#[async_trait]
pub trait ContractCustomEditor:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Registers a new custom editor provider from an extension.
	///
	/// # Parameters
	/// * `ViewType`: A unique identifier for the custom editor.
	/// * `OptionsValue`: A DTO containing options, including file patterns and
	///   webview options.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the registration.
	async fn RegisterCustomEditorProvider(
		&self,

		ViewType: String,

		OptionsValue: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Unregisters a previously registered custom editor provider.
	///
	/// # Parameters
	/// * `ViewType`: The identifier of the provider to unregister.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the removal.
	async fn UnregisterCustomEditorProvider(
		&self,

		ViewType: String,
	) -> Result<(), Common::ErrorCommon>;

	/// A notification sent from the extension host (`Cocoon`) to the main host
	/// (`Mountain`) when a custom document is saved by the user in the UI.
	///
	/// # Parameters
	/// * `ViewType`: The identifier of the custom editor.
	/// * `ResourceURI`: The URI of the document being saved.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host cannot record the save.
	async fn OnSaveCustomDocument(
		&self,

		ViewType: String,

		ResourceURI: Url,
	) -> Result<(), Common::ErrorCommon>;

	/// A request sent from the main host (`Mountain`) to the extension host
	/// (`Cocoon`) to resolve the content for a custom editor.
	///
	/// # Parameters
	/// * `ViewType`: The identifier of the custom editor.
	/// * `ResourceURI`: The URI of the document to resolve.
	/// * `WebviewPanelHandle`: The unique handle for the webview panel hosting
	///   the editor.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host cannot resolve the content.
	async fn ResolveCustomEditor(
		&self,

		ViewType: String,

		ResourceURI: Url,

		WebviewPanelHandle: String,
	) -> Result<(), Common::ErrorCommon>;
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};
