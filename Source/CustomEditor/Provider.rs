//! # CustomEditor::Provider: the custom-editor contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can manage
//! the registration and resolution of custom, Webview-based editors.
//!
//! ## Why it exists
//!
//! An extension contributes an editor for a file type; the host must register
//! it, ask it for content and be told when the user saves. One contract names
//! all three halves, so the host never reaches into the extension host and the
//! extension never reaches into the host.
//!
//! ## What it refuses
//!
//! - A concrete host: the contract is generic over the environment.
//! - A renamed view type: the identifier the extension registered is the one
//!   the host resolves.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can manage
/// the registration and resolution of custom, Webview-based editors.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Registers a new custom editor provider from an extension.
	///
	/// # Parameters
	/// * `ViewType`: A unique identifier for the custom editor.
	/// * `OptionsValue`: A DTO containing options, including file patterns and
	///   webview options.
	async fn RegisterCustomEditorProvider(
		&self,

		ViewType:String,

		OptionsValue:Value,
	) -> Result<(), Common::Enum>;

	/// Unregisters a previously registered custom editor provider.
	///
	/// # Parameters
	/// * `ViewType`: The identifier of the provider to unregister.
	async fn UnregisterCustomEditorProvider(
		&self,

		ViewType:String,
	) -> Result<(), Common::Enum>;

	/// A notification sent from the extension host (`Cocoon`) to the main host
	/// (`Mountain`) when a custom document is saved by the user in the UI.
	///
	/// # Parameters
	/// * `ViewType`: The identifier of the custom editor.
	/// * `ResourceURI`: The URI of the document being saved.
	async fn OnSaveCustomDocument(
		&self,

		ViewType:String,

		ResourceURI:Url,
	) -> Result<(), Common::Enum>;

	/// A request sent from the main host (`Mountain`) to the extension host
	/// (`Cocoon`) to resolve the content for a custom editor.
	///
	/// # Parameters
	/// * `ViewType`: The identifier of the custom editor.
	/// * `ResourceURI`: The URI of the document to resolve.
	/// * `WebviewPanelHandle`: The unique handle for the webview panel hosting
	///   the editor.
	async fn ResolveCustomEditor(
		&self,

		ViewType:String,

		ResourceURI:Url,

		WebviewPanelHandle:String,
	) -> Result<(), Common::Enum>;
}
