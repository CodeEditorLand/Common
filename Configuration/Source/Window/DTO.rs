//! # Window::DTO: window, tab and editor data transfer objects
//!
//! ## Contract
//!
//! - `TabInputKind`: tab-input discriminant with fixed `#[repr(u8)]` values
//!   from `UnknownInput = 0` to `MultiDiffInput = 11`, mirroring
//!   `extHost.protocol.js`.
//! - `Tab`, `TabGroup`, `TabGroups`, `TextEditor`, `WindowState`, `ColorTheme`
//!   and `ColorThemeKind`: serializable shapes for the `window` namespace,
//!   fields serialised `camelCase`.
//! - `WindowStateSnapshot`: the persisted main-window state wire shape
//!   (`isFocused`, `isActive`, `isFullScreen`, `zoomLevel`), distinct from the
//!   two-field `WindowState` returned by `Window::Provider::GetWindowState`.
//!   Missing `IsFocused`/`IsActive` default to `true`, missing `IsFullScreen`
//!   to `false` and missing `ZoomLevel` to `0.0` (mechanism: serde defaults).
//! - `BrowserTab`, `QuickPickSession` and `InputBoxSession`: serializable
//!   shapes for the proposed browser-tab surface and the live quick-pick /
//!   input-box controller sessions.
//! - `LinkPresentationStatus`, `LinkPresentationData`, `LinkPresentationRule`,
//!   `ShareProvider`, `ShareableItem` and `ProfileContentHandler`: the proposed
//!   link-presentation, share-provider and profile-content-handler shapes.
//! - `MUST NOT` renumber `TabInputKind` or `ColorThemeKind`: Cocoon reads the
//!   discriminants as a wire contract (mechanism: `#[repr(u8)]` and fixed
//!   assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate `Input` or `Selections` payloads: they stay opaque
//!   `Value`s because each tab/editor input kind has a different shape.
//! - Does not model event subscriptions; events cross `IPC::SkyEvent` and the
//!   extension host proxy.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;

/// The kind of a tab's input, matching VS Code's `TabInputKind`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TabInputKind {
	/// No recognised input.
	UnknownInput = 0,

	/// A plain text editor.
	TextInput = 1,

	/// A text diff editor.
	TextDiffInput = 2,

	/// A text merge editor.
	TextMergeInput = 3,

	/// A notebook editor.
	NotebookInput = 4,

	/// A notebook diff editor.
	NotebookDiffInput = 5,

	/// A custom editor.
	CustomEditorInput = 6,

	/// A webview editor.
	WebviewEditorInput = 7,

	/// A terminal editor.
	TerminalEditorInput = 8,

	/// An interactive window editor.
	InteractiveEditorInput = 9,

	/// A chat editor.
	ChatEditorInput = 10,

	/// A multi-diff editor.
	MultiDiffInput = 11,
}

/// The kind of the active colour theme, matching VS Code's
/// `ColorThemeKind`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ColorThemeKind {
	/// A light theme.
	Light = 1,

	/// A dark theme.
	Dark = 2,

	/// A high-contrast theme.
	HighContrast = 3,

	/// A light high-contrast theme.
	HighContrastLight = 4,
}

/// What caused a text-editor selection change.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TextEditorSelectionChangeKind {
	/// A keyboard action.
	Keyboard = 1,

	/// A mouse action.
	Mouse = 2,

	/// A command.
	Command = 3,
}

/// How a range is revealed in a text editor.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum TextEditorRevealType {
	/// The default reveal behaviour.
	Default = 0,

	/// Reveal in the centre.
	InCenter = 1,

	/// Reveal in the centre if outside the viewport.
	InCenterIfOutsideViewport = 2,

	/// Reveal at the top.
	AtTop = 3,
}

/// One editor tab.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Tab {
	/// The tab's display label.
	pub Label:String,

	/// Whether this tab is the active tab of its group.
	pub IsActive:bool,

	/// Whether the tab's input is dirty.
	pub IsDirty:bool,

	/// Whether the tab is pinned.
	pub IsPinned:bool,

	/// Whether the tab is in preview mode.
	pub IsPreview:bool,

	/// Whether the tab's group is the active group.
	pub IsGroupActive:bool,

	/// The tab-input discriminant.
	pub InputKind:TabInputKind,

	/// The opaque input payload for `InputKind`.
	pub Input:Value,
}

/// One tab group.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TabGroup {
	/// Whether this group is the active group.
	pub IsActive:bool,

	/// The view column the group occupies.
	pub ViewColumn:u32,

	/// The tabs in this group, in display order.
	pub Tabs:Vec<Tab>,
}

/// The complete tab and tab-group state.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TabGroups {
	/// Every tab group, in display order.
	pub All:Vec<TabGroup>,

	/// The active tab group.
	pub ActiveTabGroup:TabGroup,
}

/// One text editor's observable state.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TextEditor {
	/// The URI of the edited document.
	#[serde(with = "URLSerializationHelper")]
	pub DocumentURI:Url,

	/// The view column the editor occupies.
	pub ViewColumn:u32,

	/// Whether this editor is active.
	pub IsActive:bool,

	/// Whether this editor is visible.
	pub IsVisible:bool,

	/// The editor's selections as opaque DTOs.
	pub Selections:Vec<Value>,

	/// The editor's options as an opaque DTO.
	pub Options:Value,

	/// The editor's visible ranges as opaque DTOs.
	pub VisibleRanges:Vec<Value>,
}

/// The workbench window state.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WindowState {
	/// Whether the window is focused.
	pub Focused:bool,

	/// Whether the window is active.
	pub Active:bool,
}

/// The active colour theme.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ColorTheme {
	/// The theme kind.
	pub Kind:ColorThemeKind,

	/// The theme's display label.
	pub Label:String,

	/// The theme's identifier.
	pub ID:String,
}

/// One browser tab open in the workbench (proposed `window.browserTabs`
/// surface).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BrowserTab {
	/// The browser tab's identifier.
	pub ID:String,

	/// The browser tab's URL.
	pub URL:String,

	/// The browser tab's display title.
	pub Title:String,

	/// The view column the tab occupies, when known.
	pub ViewColumn:Option<u32>,

	/// Whether the browser tab is active.
	pub Active:bool,

	/// The tab's opaque state payload.
	pub State:Option<Value>,
}

/// The observable state of a live quick-pick controller session
/// (`window.createQuickPick`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuickPickSession {
	/// The host-assigned session identifier.
	pub ID:u32,

	/// The session's items, opaque because each item kind has its own shape.
	pub Items:Vec<Value>,

	/// The identifiers of the active items.
	pub ActiveItems:Vec<String>,

	/// The identifiers of the selected items.
	pub SelectedItems:Vec<String>,

	/// The current filter value.
	pub Value:String,

	/// The session's title.
	pub Title:Option<String>,

	/// The session's placeholder.
	pub PlaceHolder:Option<String>,

	/// Whether more than one item may be selected.
	pub CanSelectMany:bool,

	/// The current validation message, when one is shown.
	pub ValidationMessage:Option<String>,

	/// The validation severity (VS Code `QuickPickItemSeverity`).
	pub Severity:Option<u8>,
}

/// The observable state of a live input-box controller session
/// (`window.createInputBox`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InputBoxSession {
	/// The host-assigned session identifier.
	pub ID:u32,

	/// The current value.
	pub Value:String,

	/// The session's title.
	pub Title:Option<String>,

	/// The session's placeholder.
	pub PlaceHolder:Option<String>,

	/// The session's prompt.
	pub Prompt:Option<String>,

	/// Whether the value is masked.
	pub Password:bool,

	/// The current validation message, when one is shown.
	pub ValidationMessage:Option<String>,

	/// The validation severity (VS Code `InputBoxValidationSeverity`).
	pub Severity:Option<u8>,
}

/// One link-presentation status.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkPresentationStatus {
	/// The semantic status kind.
	pub Kind:String,

	/// The status label.
	pub Label:String,
}

/// The insertion/deletion counts of a link presentation.
#[derive(
	Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq,
)]
#[serde(rename_all = "camelCase")]
pub struct LinkPresentationChanges {
	/// The insertion count.
	pub Insertions:u32,

	/// The deletion count.
	pub Deletions:u32,
}

/// The presentation data for one resource link.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LinkPresentationData {
	/// The semantic presentation kind.
	pub Kind:String,

	/// The optional title.
	pub Title:Option<String>,

	/// The optional detail text.
	pub Detail:Option<String>,

	/// The optional reference text.
	pub Reference:Option<String>,

	/// The primary status.
	pub Status:Option<LinkPresentationStatus>,

	/// The secondary status.
	pub SecondaryStatus:Option<LinkPresentationStatus>,

	/// The optional change counts.
	pub Changes:Option<LinkPresentationChanges>,

	/// The optional tooltip.
	pub Tooltip:Option<String>,

	/// The optional ARIA label.
	pub AriaLabel:Option<String>,

	/// Whether the provider is still resolving the presentation.
	pub IsLoading:Option<bool>,
}

/// One link-presentation rule.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LinkPresentationRule {
	/// The identifier of the provider selected by this rule.
	pub ID:String,

	/// The regular expression matched against the canonical URI string.
	pub URIPattern:String,

	/// The semantic kind produced by the provider.
	pub Kind:String,
}

/// One share provider's metadata.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ShareProvider {
	/// The provider's unique identifier.
	pub ID:String,

	/// The provider's display label.
	pub Label:String,

	/// The provider's ordering priority.
	pub Priority:i32,
}

/// One item that can be shared.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShareableItem {
	/// The URI of the resource to share.
	pub ResourceURI:String,

	/// The optional selection within the resource.
	pub Selection:Option<Value>,
}

/// One profile-content handler's metadata.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProfileContentHandler {
	/// The handler's identifier.
	pub ID:String,

	/// The handler's display name.
	pub Name:String,

	/// The handler's optional description.
	pub Description:Option<String>,
}

/// Default focus flag used when `IsFocused` is absent from serialized input.
fn DefaultFocused() -> bool { true }

/// Default active flag used when `IsActive` is absent from serialized input.
fn DefaultActive() -> bool { true }

/// Default zoom level used when `ZoomLevel` is absent from serialized input.
fn DefaultZoomLevel() -> f64 { 0.0 }

/// The persisted main-window state wire shape.
///
/// Mirrors the Mountain `ApplicationState::DTO::WindowStateDTO` payload:
/// focus, active, fullscreen and zoom. The main window starts focused and
/// active; `IsFullScreen` defaults to `false` and `ZoomLevel` to `0.0`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct WindowStateSnapshot {
	/// Whether the window currently has input focus.
	#[serde(default = "DefaultFocused")]
	pub IsFocused:bool,

	/// Whether the application window is active.
	#[serde(default = "DefaultActive")]
	pub IsActive:bool,

	/// Whether the window is in fullscreen mode.
	#[serde(default)]
	pub IsFullScreen:bool,

	/// Zoom level for content scaling.
	#[serde(default = "DefaultZoomLevel")]
	pub ZoomLevel:f64,
}

impl Default for WindowStateSnapshot {
	/// The main window starts focused and active with no fullscreen or zoom.
	fn default() -> Self {
		Self {
			IsFocused:true,

			IsActive:true,

			IsFullScreen:false,

			ZoomLevel:0.0,
		}
	}
}
