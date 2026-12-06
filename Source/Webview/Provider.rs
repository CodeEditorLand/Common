//! # Webview::Provider: the webview-panel contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can manage
//! Webview panels: create, dispose, reveal, set content and options, and post
//! a message to the content script.
//!
//! ## Why it exists
//!
//! The host owns the UI framework (Tauri, Electron); the extension host owns
//! the content. One contract is the seam, so the extension never learns which
//! framework renders it.
//!
//! ## What it refuses
//!
//! - A concrete UI framework: the contract names panels, not windows.
//! - A renamed handle: the handle the host returns is the one every later
//!   call carries.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can manage
/// Webview panels.
///
/// Defines all the operations necessary for creating Webview-based UI, setting
/// their content, and managing their lifecycle, abstracting away the specific
/// UI framework (e.g., Tauri, Electron) being used by the host.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Creates a new Webview panel.
	///
	/// # Parameters
	/// * `ExtensionDataValue`: DTO containing information about the extension
	///   creating the panel.
	/// * `ViewType`: A unique string identifying the type of the Webview.
	/// * `Title`: The initial title for the Webview panel.
	/// * `ShowOptionsValue`: DTO specifying the view column to show the panel
	///   in.
	/// * `PanelOptionsValue`: DTO specifying behavior options for the panel
	///   (e.g., enable scripts).
	/// * `ContentOptionsValue`: DTO specifying content options (e.g., local
	///   resource roots).
	///
	/// # Returns
	/// A `Result` containing a unique handle (string) for the new Webview, or
	/// a `Error::Common::Enum` on failure.
	async fn CreateWebviewPanel(
		&self,

		// DTO: WebviewExtensionDescriptionDTO
		ExtensionDataValue:Value,

		ViewType:String,

		Title:String,

		// DTO: WebviewShowOptionsDTO
		ShowOptionsValue:Value,

		// DTO: WebviewPanelOptionsDTO
		PanelOptionsValue:Value,

		// DTO: Webview::DTO::ContentOptions
		ContentOptionsValue:Value,
	) -> Result<String, Common::Enum>;

	/// Disposes of a Webview panel, removing it from the UI.
	///
	/// # Parameters
	/// * `Handle`: The unique handle of the Webview panel to dispose.
	async fn DisposeWebviewPanel(
		&self,

		Handle:String,
	) -> Result<(), Common::Enum>;

	/// Reveals an existing Webview panel, bringing it to the front.
	///
	/// # Parameters
	/// * `Handle`: The unique handle of the Webview panel to reveal.
	/// * `ShowOptionsValue`: DTO specifying the view column to show the panel
	///   in.
	async fn RevealWebviewPanel(
		&self,

		Handle:String,

		// DTO: WebviewShowOptionsDTO
		ShowOptionsValue:Value,
	) -> Result<(), Common::Enum>;

	/// Sets various options for a Webview panel, such as its title and icon
	/// path.
	///
	/// # Parameters
	/// * `Handle`: The unique handle of the Webview panel to update.
	/// * `OptionsValue`: A DTO (`WebviewPanelOptionsUpdateDTO`) containing the
	///   options to set.
	async fn SetWebviewOptions(
		&self,

		Handle:String,

		OptionsValue:Value,
	) -> Result<(), Common::Enum>;

	/// Sets the HTML content of a Webview panel.
	///
	/// # Parameters
	/// * `Handle`: The unique handle of the Webview panel.
	/// * `HTML`: The HTML string to set as the content.
	async fn SetWebviewHTML(
		&self,

		Handle:String,

		HTML:String,
	) -> Result<(), Common::Enum>;

	/// Posts a message from the extension host to the Webview content script.
	///
	/// # Parameters
	/// * `Handle`: The unique handle of the target Webview panel.
	/// * `Message`: The JSON-serializable message to post.
	///
	/// # Returns
	/// `Ok(true)` if the message was posted successfully.
	async fn PostMessageToWebview(
		&self,

		Handle:String,

		Message:Value,
	) -> Result<bool, Common::Enum>;
}
