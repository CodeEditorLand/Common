//! # Window::DTO::Session::QuickPickSession: the observable state of a live quick-pick controller session (`window.createQuickPick`)
//!
//! ## Contract
//!
//! - `SessionQuickPickSession` is the observable state of a live quick-pick
//!   controller session (`window.createQuickPick`): `ID`, `Items`,
//!   `ActiveItems`, `SelectedItems`, `Value`, `Title`, `PlaceHolder`,
//!   `CanSelectMany`, `ValidationMessage`, `Severity`, plus the optional
//!   live-controller `ValueSelection` and `Busy`.
//! - `ValueSelection` is the current `[start, end]` character-offset pair (VS
//!   Code `QuickPick.valueSelection`) and serializes as a two-number JSON array
//!   under `valueSelection`; `Busy` is the controller's busy flag and
//!   serializes as a boolean under `busy`. Both are additive `Option` fields
//!   and omitted while `None`, so a snapshot without them keeps the historic
//!   wire shape (mechanism: `#[serde(skip_serializing_if =
//!   "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not clamp `ValueSelection` to `Value`: the controller owns the filter
//!   text and decides how an out-of-range selection is presented.
//! - Does not drive the quick pick: the window provider stores the snapshot and
//!   the Sky bridge applies it to the live widget.

/// The observable state of a live quick-pick controller session
/// (`window.createQuickPick`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionQuickPickSession {
	/// The host-assigned session identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: u32,

	/// The session's items, opaque because each item kind has its own shape.
	pub Items: Vec<Value>,

	/// The identifiers of the active items.
	pub ActiveItems: Vec<String>,

	/// The identifiers of the selected items.
	pub SelectedItems: Vec<String>,

	/// The current filter value.
	pub Value: String,

	/// The session's title.
	pub Title: Option<String>,

	/// The session's placeholder.
	pub PlaceHolder: Option<String>,

	/// Whether more than one item may be selected.
	pub CanSelectMany: bool,

	/// The current validation message, when one is shown.
	pub ValidationMessage: Option<String>,

	/// The validation severity (VS Code `QuickPickItemSeverity`).
	pub Severity: Option<u8>,

	/// The current selection range `[start, end]` (character offsets inside
	/// `Value`), or `None` when the session reports no selection.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ValueSelection: Option<(u32, u32)>,

	/// Whether the quick pick is busy (for example while loading items), or
	/// `None` when the session reports no busy flag.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Busy: Option<bool>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
