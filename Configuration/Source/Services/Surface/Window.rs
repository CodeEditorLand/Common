//! # Window: the window, editor-tab and terminal-surface contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the
//!   `window` namespace surface: `GetActiveTextEditor`,
//!   `GetVisibleTextEditors`, `ShowTextDocument`, `GetActiveTab`, `GetTabs`,
//!   `GetTabGroups`, `GetWindowState`, `GetActiveColorTheme`,
//!   `GetActiveTerminal` and `GetTerminals`.
//! - The live quick-pick / input-box controller surface (`CreateQuickPick`,
//!   `CreateInputBox`, `UpdateQuickPick`, `UpdateInputBox`,
//!   `SetQuickPickItems`, `SetQuickPickActiveItems`,
//!   `SetQuickPickValidationMessage`, `ValidateInputBox`, `ShowQuickInput`,
//!   `HideQuickInput`, `DisposeQuickInput`, `GetQuickPickSession` and
//!   `GetInputBoxSession`) is declared with honest defaults: absent reads
//!   return `Ok(None)` and unwired mutations return
//!   `Common::Enum::NotImplemented`.
//! - The proposed browser-tab surface (`GetActiveBrowserTab`, `GetBrowserTabs`,
//!   `OpenBrowserTab` and `CloseBrowserTab`) is declared with honest defaults:
//!   absent reads return `Ok(None)`/`Ok(Vec::new())` and unwired mutations
//!   return `Common::Enum::NotImplemented`.
//! - The proposed chat-panel, link-presentation, native-handle,
//!   profile-content-handler and share-provider surfaces are declared with
//!   honest absent/empty defaults or `Common::Enum::NotImplemented`.
//! - `MUST` answer `Ok(None)` for an absent active editor, tab, terminal or
//!   theme and `Err(Common::Enum)` only for a host failure (mechanism:
//!   `Result<Option<_>, Common::Enum>`).
//! - `MUST` carry tab input as the `DTO::Tab::TabInputKind::TabTabInputKind`
//!   discriminant plus an opaque `Value` payload, because each input kind has a
//!   different payload (mechanism: `DTO::Tab::Tab::TabTab`).
//! - `OnDidChangeActiveTextEditor`, `OnDidChangeVisibleTextEditors`,
//!   `OnDidChangeTextEditorSelection`, `OnDidChangeTextEditorVisibleRanges`,
//!   `OnDidChangeTextEditorOptions`, `OnDidChangeTextEditorViewColumn`,
//!   `OnDidChangeWindowState`, `OnDidChangeActiveColorTheme`,
//!   `OnDidChangeTabs`, `OnDidChangeTabGroups`, `OnDidChangeActiveTerminal`,
//!   `OnDidOpenTerminal`, `OnDidCloseTerminal` and `OnDidChangeTerminalState`
//!   are provided subscriptions defaulting to `Common::Enum::NotImplemented`.
//! - Refuses a failed window operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Mountain's `Environment::WindowProvider` overrides the quick-input,
//!   browser-tab, chat-panel, link-presentation, share,
//!   profile-content-handler, native-handle and `OnDid*` defaults over host
//!   state; the defaults above remain the contract for an environment without
//!   that provider.
//! - Does not render the workbench, own tab state or drive the editor model:
//!   the host and `Sky` own rendering and state.
//! - Does not deliver event payloads itself: the subscription methods record a
//!   listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and event
//!   delivery is out-of-band through the Sky event channel and the extension
//!   host's `MainThreadEditorTabs` proxy.
//! - Does not cover `withProgress`, status-bar items or webview panels: those
//!   live in `Output`, `StatusBar`, `UserInterface` and `Webview`.

/// Data transfer objects for the window and editor-tab surface.
pub mod DTO;

/// The `window` namespace contract for an environment component: active and
/// visible editors, tabs and tab groups, window state, colour theme and
/// terminals.
#[async_trait]
pub trait SurfaceWindow: Environment::RuntimeEnvironment + Send + Sync {
	/// Returns the active text editor, or `None` when no editor is active.
	async fn GetActiveTextEditor(
		&self,
	) -> Result<
		Option<DTO::Editor::TextEditor::EditorTextEditor>,
		Common::ErrorCommon,
	>;

	/// Returns every visible text editor.
	async fn GetVisibleTextEditors(
		&self,
	) -> Result<
		Vec<DTO::Editor::TextEditor::EditorTextEditor>,
		Common::ErrorCommon,
	>;

	/// Shows the text document at `DocumentURI` and returns the resulting
	/// editor description.
	async fn ShowTextDocument(
		&self,

		DocumentURI: Url,

		Options: Value,
	) -> Result<DTO::Editor::TextEditor::EditorTextEditor, Common::ErrorCommon>;

	/// Returns the active tab, or `None` when no tab is active.
	async fn GetActiveTab(
		&self,
	) -> Result<Option<DTO::Tab::Tab::TabTab>, Common::ErrorCommon>;

	/// Returns every tab and tab group as a `DTO::Tab::TabGroups::TabTabGroups`
	/// value.
	async fn GetTabs(
		&self,
	) -> Result<DTO::Tab::TabGroups::TabTabGroups, Common::ErrorCommon>;

	/// Returns every tab group as a `DTO::Tab::TabGroups::TabTabGroups` value.
	async fn GetTabGroups(
		&self,
	) -> Result<DTO::Tab::TabGroups::TabTabGroups, Common::ErrorCommon>;

	/// Returns the current window state as a
	/// `DTO::State::WindowState::StateWindowState` value.
	async fn GetWindowState(
		&self,
	) -> Result<DTO::State::WindowState::StateWindowState, Common::ErrorCommon>;

	/// Returns the active colour theme as a
	/// `DTO::State::ColorTheme::StateColorTheme` value.
	async fn GetActiveColorTheme(
		&self,
	) -> Result<DTO::State::ColorTheme::StateColorTheme, Common::ErrorCommon>;

	/// Returns the active terminal, or `None` when no terminal is active.
	async fn GetActiveTerminal(
		&self,
	) -> Result<Option<Value>, Common::ErrorCommon>;

	/// Returns every open terminal.
	async fn GetTerminals(&self) -> Result<Vec<Value>, Common::ErrorCommon>;

	/// Creates a live quick-pick controller session and returns its handle.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire quick-pick sessions.
	async fn CreateQuickPick(
		&self,

		Options: Option<Value>,
	) -> Result<u32, Common::ErrorCommon> {
		let _ = Options;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::CreateQuickPick".to_string(),
		})
	}

	/// Creates a live input-box controller session and returns its handle.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire input-box sessions.
	async fn CreateInputBox(
		&self,

		Options: Option<Value>,
	) -> Result<u32, Common::ErrorCommon> {
		let _ = Options;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::CreateInputBox".to_string(),
		})
	}

	/// Updates the properties of the quick-pick session `SessionID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire quick-pick sessions.
	async fn UpdateQuickPick(
		&self,

		SessionID: u32,

		Options: Value,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (SessionID, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::UpdateQuickPick".to_string(),
		})
	}

	/// Updates the properties of the input-box session `SessionID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire input-box sessions.
	async fn UpdateInputBox(
		&self,

		SessionID: u32,

		Options: Value,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (SessionID, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::UpdateInputBox".to_string(),
		})
	}

	/// Replaces the item list of the quick-pick session `SessionID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire quick-pick sessions.
	async fn SetQuickPickItems(
		&self,

		SessionID: u32,

		Items: Vec<Value>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (SessionID, Items);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::SetQuickPickItems".to_string(),
		})
	}

	/// Replaces the active items of the quick-pick session `SessionID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire quick-pick sessions.
	async fn SetQuickPickActiveItems(
		&self,

		SessionID: u32,

		ActiveItems: Vec<Value>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (SessionID, ActiveItems);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::SetQuickPickActiveItems".to_string(),
		})
	}

	/// Shows or clears the validation message of the quick-pick session
	/// `SessionID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire quick-pick sessions.
	async fn SetQuickPickValidationMessage(
		&self,

		SessionID: u32,

		Message: Option<String>,

		Severity: Option<u8>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (SessionID, Message, Severity);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::SetQuickPickValidationMessage".to_string(),
		})
	}

	/// Validates `Value` for the input-box session `SessionID`.
	///
	/// Returns the validation message and severity as an opaque value, or
	/// `None` when the value is valid.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire input-box validation.
	async fn ValidateInputBox(
		&self,

		SessionID: u32,

		Value: String,
	) -> Result<Option<Value>, Common::ErrorCommon> {
		let _ = (SessionID, Value);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::ValidateInputBox".to_string(),
		})
	}

	/// Shows the quick-input session `SessionID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire quick-input sessions.
	async fn ShowQuickInput(
		&self,

		SessionID: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = SessionID;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::ShowQuickInput".to_string(),
		})
	}

	/// Hides the quick-input session `SessionID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire quick-input sessions.
	async fn HideQuickInput(
		&self,

		SessionID: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = SessionID;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::HideQuickInput".to_string(),
		})
	}

	/// Disposes the quick-input session `SessionID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire quick-input sessions.
	async fn DisposeQuickInput(
		&self,

		SessionID: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = SessionID;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::DisposeQuickInput".to_string(),
		})
	}

	/// Returns the current state of the quick-pick session `SessionID`, or
	/// `None` when the session is unknown.
	async fn GetQuickPickSession(
		&self,

		SessionID: u32,
	) -> Result<
		Option<DTO::Session::QuickPickSession::SessionQuickPickSession>,
		Common::ErrorCommon,
	> {
		let _ = SessionID;

		Ok(None)
	}

	/// Returns the current state of the input-box session `SessionID`, or
	/// `None` when the session is unknown.
	async fn GetInputBoxSession(
		&self,

		SessionID: u32,
	) -> Result<
		Option<DTO::Session::InputBoxSession::SessionInputBoxSession>,
		Common::ErrorCommon,
	> {
		let _ = SessionID;

		Ok(None)
	}

	/// Returns the active browser tab, or `None` when none is active.
	async fn GetActiveBrowserTab(
		&self,
	) -> Result<
		Option<DTO::Session::BrowserTab::SessionBrowserTab>,
		Common::ErrorCommon,
	> {
		Ok(None)
	}

	/// Returns every open browser tab.
	async fn GetBrowserTabs(
		&self,
	) -> Result<
		Vec<DTO::Session::BrowserTab::SessionBrowserTab>,
		Common::ErrorCommon,
	> {
		Ok(Vec::new())
	}

	/// Opens a browser tab at `URL` and returns its descriptor.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire browser tabs.
	async fn OpenBrowserTab(
		&self,

		URL: String,

		ViewColumn: Option<u32>,

		Options: Option<Value>,
	) -> Result<DTO::Session::BrowserTab::SessionBrowserTab, Common::ErrorCommon>
	{
		let _ = (URL, ViewColumn, Options);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OpenBrowserTab".to_string(),
		})
	}

	/// Closes the browser tab identified by `BrowserID`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire browser tabs.
	async fn CloseBrowserTab(
		&self,

		BrowserID: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = BrowserID;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::CloseBrowserTab".to_string(),
		})
	}

	/// Subscribes to `window.onDidChangeActiveTextEditor` for
	/// `ListenerHandle`.
	async fn OnDidChangeActiveTextEditor(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeActiveTextEditor".to_string(),
		})
	}

	/// Subscribes to `window.onDidChangeVisibleTextEditors` for
	/// `ListenerHandle`.
	async fn OnDidChangeVisibleTextEditors(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeVisibleTextEditors".to_string(),
		})
	}

	/// Subscribes to `window.onDidChangeTextEditorSelection` for
	/// `ListenerHandle`.
	async fn OnDidChangeTextEditorSelection(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeTextEditorSelection".to_string(),
		})
	}

	/// Subscribes to `window.onDidChangeTextEditorVisibleRanges` for
	/// `ListenerHandle`.
	async fn OnDidChangeTextEditorVisibleRanges(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeTextEditorVisibleRanges"
				.to_string(),
		})
	}

	/// Subscribes to `window.onDidChangeTextEditorOptions` for
	/// `ListenerHandle`.
	async fn OnDidChangeTextEditorOptions(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeTextEditorOptions".to_string(),
		})
	}

	/// Subscribes to `window.onDidChangeTextEditorViewColumn` for
	/// `ListenerHandle`.
	async fn OnDidChangeTextEditorViewColumn(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeTextEditorViewColumn".to_string(),
		})
	}

	/// Subscribes to `window.onDidChangeWindowState` for `ListenerHandle`.
	async fn OnDidChangeWindowState(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeWindowState".to_string(),
		})
	}

	/// Subscribes to `window.onDidChangeActiveColorTheme` for
	/// `ListenerHandle`.
	async fn OnDidChangeActiveColorTheme(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeActiveColorTheme".to_string(),
		})
	}

	/// Subscribes to `window.tabGroups.onDidChangeTabs` for `ListenerHandle`.
	async fn OnDidChangeTabs(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeTabs".to_string(),
		})
	}

	/// Subscribes to `window.tabGroups.onDidChangeTabGroups` for
	/// `ListenerHandle`.
	async fn OnDidChangeTabGroups(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeTabGroups".to_string(),
		})
	}

	/// Subscribes to `window.onDidChangeActiveTerminal` for `ListenerHandle`.
	async fn OnDidChangeActiveTerminal(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeActiveTerminal".to_string(),
		})
	}

	/// Subscribes to `window.onDidOpenTerminal` for `ListenerHandle`.
	async fn OnDidOpenTerminal(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidOpenTerminal".to_string(),
		})
	}

	/// Subscribes to `window.onDidCloseTerminal` for `ListenerHandle`.
	async fn OnDidCloseTerminal(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidCloseTerminal".to_string(),
		})
	}

	/// Subscribes to `window.onDidChangeTerminalState` for `ListenerHandle`.
	async fn OnDidChangeTerminalState(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeTerminalState".to_string(),
		})
	}

	/// Returns the resource URI of the active chat panel session, or `None`.
	async fn GetActiveChatPanelSessionResource(
		&self,
	) -> Result<Option<Url>, Common::ErrorCommon> {
		Ok(None)
	}

	/// Subscribes to active chat panel session changes for `ListenerHandle`.
	async fn OnDidChangeActiveChatPanelSessionResource(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeActiveChatPanelSessionResource"
				.to_string(),
		})
	}

	/// Returns the rules of the currently available link-presentation
	/// providers.
	async fn GetLinkPresentationRules(
		&self,
	) -> Result<
		Vec<DTO::Link::LinkPresentationRule::LinkLinkPresentationRule>,
		Common::ErrorCommon,
	> {
		Ok(Vec::new())
	}

	/// Subscribes to link-presentation rule changes for `ListenerHandle`.
	async fn OnDidChangeLinkPresentationRules(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::OnDidChangeLinkPresentationRules".to_string(),
		})
	}

	/// Creates a live link-presentation watcher for `Resource` using the
	/// provider `ProviderID` and returns its handle.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire link presentations.
	async fn CreateLinkPresentationWatcher(
		&self,

		ProviderID: String,

		Resource: Url,
	) -> Result<u32, Common::ErrorCommon> {
		let _ = (ProviderID, Resource);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::CreateLinkPresentationWatcher".to_string(),
		})
	}

	/// Registers the link-presentation provider declared by `ProviderID`.
	async fn RegisterLinkPresentationProvider(
		&self,

		ProviderID: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (ProviderID, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::RegisterLinkPresentationProvider".to_string(),
		})
	}

	/// Returns the native window handle of the active window, or `None`.
	async fn GetNativeHandle(
		&self,
	) -> Result<Option<Vec<u8>>, Common::ErrorCommon> {
		Ok(None)
	}

	/// Registers a profile-content handler for `HandlerID`.
	async fn RegisterProfileContentHandler(
		&self,

		HandlerID: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (HandlerID, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::RegisterProfileContentHandler".to_string(),
		})
	}

	/// Registers a share provider for `SelectorDTO`.
	async fn RegisterShareProvider(
		&self,

		SelectorDTO: Value,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (SelectorDTO, ProviderHandle, SideCarIdentifier);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Window::RegisterShareProvider".to_string(),
		})
	}

	/// Returns every registered share provider.
	async fn GetShareProviders(
		&self,
	) -> Result<
		Vec<DTO::Share::ShareProvider::ShareShareProvider>,
		Common::ErrorCommon,
	> {
		Ok(Vec::new())
	}
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common};
