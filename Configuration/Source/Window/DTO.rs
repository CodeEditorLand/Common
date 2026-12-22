//! # Window::DTO: window, tab and editor data transfer objects
//!
//! ## Contract
//!
//! - `TabInputKind`: tab-input discriminant with fixed `#[repr(u8)]` values
//!   from `UnknownInput = 0` to `MultiDiffInput = 11`, mirroring
//!   `extHost.protocol.js`.
//! - `Tab`, `TabGroup`, `TabGroups`, `TextEditor`, `WindowState`,
//!   `ColorTheme` and `ColorThemeKind`: serializable shapes for the `window`
//!   namespace, fields serialised `camelCase`.
//! - `MUST NOT` renumber `TabInputKind` or `ColorThemeKind`: Cocoon reads the
//!   discriminants as a wire contract (mechanism: `#[repr(u8)]` and fixed
//!   assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde
//!   enum deserialization).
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
