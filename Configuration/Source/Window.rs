//! # Window: the window, editor-tab and terminal-surface contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares the `window` namespace
//!   surface: `GetActiveTextEditor`, `GetVisibleTextEditors`,
//!   `ShowTextDocument`, `GetActiveTab`, `GetTabs`, `GetTabGroups`,
//!   `GetWindowState`, `GetActiveColorTheme`, `GetActiveTerminal` and
//!   `GetTerminals`.
//! - `MUST` answer `Ok(None)` for an absent active editor, tab, terminal or
//!   theme and `Err(Common::Enum)` only for a host failure (mechanism:
//!   `Result<Option<_>, Common::Enum>`).
//! - `MUST` carry tab input as the `DTO::TabInputKind` discriminant plus an
//!   opaque `Value` payload, because each input kind has a different payload
//!   (mechanism: `DTO::Tab`).
//! - Refuses a failed window operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not render the workbench, own tab state or drive the editor model:
//!   the host and `Sky` own rendering and state.
//! - Does not model `window.tabGroups.onDidChangeTabs` or
//!   `onDidChangeTabGroups` events as trait methods; event delivery crosses
//!   the Sky event channel and the extension host's `MainThreadEditorTabs`
//!   proxy.
//! - Does not cover `withProgress`, status-bar items or webview panels: those
//!   live in `Output`, `StatusBar`, `UserInterface` and `Webview`.

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};

/// Data transfer objects for the window and editor-tab surface.
pub mod DTO;

/// The `window` namespace contract for an environment component: active and
/// visible editors, tabs and tab groups, window state, colour theme and
/// terminals.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Returns the active text editor, or `None` when no editor is active.
	async fn GetActiveTextEditor(&self)
	-> Result<Option<DTO::TextEditor>, Common::Enum>;

	/// Returns every visible text editor.
	async fn GetVisibleTextEditors(&self)
	-> Result<Vec<DTO::TextEditor>, Common::Enum>;

	/// Shows the text document at `DocumentURI` and returns the resulting
	/// editor description.
	async fn ShowTextDocument(
		&self,

		DocumentURI:Url,

		Options:Value,
	) -> Result<DTO::TextEditor, Common::Enum>;

	/// Returns the active tab, or `None` when no tab is active.
	async fn GetActiveTab(&self) -> Result<Option<DTO::Tab>, Common::Enum>;

	/// Returns every tab and tab group as a `DTO::TabGroups` value.
	async fn GetTabs(&self) -> Result<DTO::TabGroups, Common::Enum>;

	/// Returns every tab group as a `DTO::TabGroups` value.
	async fn GetTabGroups(&self) -> Result<DTO::TabGroups, Common::Enum>;

	/// Returns the current window state as a `DTO::WindowState` value.
	async fn GetWindowState(&self) -> Result<DTO::WindowState, Common::Enum>;

	/// Returns the active colour theme as a `DTO::ColorTheme` value.
	async fn GetActiveColorTheme(&self) -> Result<DTO::ColorTheme, Common::Enum>;

	/// Returns the active terminal, or `None` when no terminal is active.
	async fn GetActiveTerminal(&self) -> Result<Option<Value>, Common::Enum>;

	/// Returns every open terminal.
	async fn GetTerminals(&self) -> Result<Vec<Value>, Common::Enum>;
}
