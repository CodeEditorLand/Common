//! # Webview::Provider: the webview-panel contract
//!
//! ## Contract
//!
//! - `CreateWebviewPanel(ExtensionDataValue, ViewType, Title, ShowOptionsValue,
//!   PanelOptionsValue, ContentOptionsValue) -> Result<String, Common::Enum>`:
//!   creates a panel and returns the handle every later call carries.
//! - `DisposeWebviewPanel(Handle) -> Result<(), Common::Enum>`: removes the
//!   panel from the UI.
//! - `RevealWebviewPanel(Handle, ShowOptionsValue) -> Result<(),
//!   Common::Enum>`: brings an existing panel to the front.
//! - `SetWebviewOptions(Handle, OptionsValue) -> Result<(), Common::Enum>`:
//!   updates the panel's options, such as its title and icon path.
//! - `SetWebviewHTML(Handle, HTML) -> Result<(), Common::Enum>`: sets the
//!   panel's HTML content.
//! - `PostMessageToWebview(Handle, Message) -> Result<bool, Common::Enum>`:
//!   posts a JSON message to the content script; `Ok(true)` when posted.
//! - `RegisterWebviewPanelSerializer`, `RegisterWebviewViewProvider` and
//!   `UnregisterWebviewViewProvider` default to an honest
//!   `Common::Enum::NotImplemented` refusal so an implementation that does not
//!   wire the webview-provider families still satisfies the contract.
//! - `MUST` address an existing panel by the `Handle` returned from
//!   `CreateWebviewPanel` (mechanism: the `Handle` argument of every other
//!   method).
//!
//! ## Limits
//!
//! - Does not name a UI framework: the contract names panels, not windows.
//! - Does not model the DTO shapes: `ExtensionDataValue`, `ShowOptionsValue`,
//!   `PanelOptionsValue`, `OptionsValue` and `Message` are opaque `Value`s.
//! - Does not say what a stale `Handle` does: the provider decides the error.
//!
//! Because: the host owns the UI framework (Tauri, Electron) and the extension
//! host owns the content, so one contract is the seam.

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};

/// The webview-panel contract for an environment component: creating panels,
/// setting their content and options, and managing their lifecycle.
///
/// Abstracts away the specific UI framework (e.g., Tauri, Electron) used by
/// the host.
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
	/// A `Result` containing a unique handle (string) for the new Webview.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot create the panel.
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

		// DTO: Webview::DTO
		ContentOptionsValue:Value,
	) -> Result<String, Common::Enum>;

	/// Disposes of a Webview panel, removing it from the UI.
	///
	/// # Parameters
	/// * `Handle`: The unique handle of the Webview panel to dispose.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot dispose the panel.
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
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot reveal the panel.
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
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot update the panel's
	/// options.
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
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot set the panel's
	/// content.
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
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot post the message.
	async fn PostMessageToWebview(
		&self,

		Handle:String,

		Message:Value,
	) -> Result<bool, Common::Enum>;

	/// Registers a webview panel serializer for `ViewType`.
	async fn RegisterWebviewPanelSerializer(
		&self,

		ViewType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Common::Enum> {
		let _ = (ViewType, ProviderHandle, SideCarIdentifier);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Webview::RegisterWebviewPanelSerializer".to_string(),
		})
	}

	/// Registers a webview view provider for `ViewID`.
	async fn RegisterWebviewViewProvider(
		&self,

		ViewID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Common::Enum> {
		let _ = (ViewID, ProviderHandle, SideCarIdentifier, Options);

		Err(Common::Enum::NotImplemented {
			FeatureName:"Webview::RegisterWebviewViewProvider".to_string(),
		})
	}

	/// Removes the webview view provider registered for `ViewID`.
	async fn UnregisterWebviewViewProvider(
		&self,

		ViewID:String,
	) -> Result<(), Common::Enum> {
		let _ = ViewID;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Webview::UnregisterWebviewViewProvider".to_string(),
		})
	}
}
