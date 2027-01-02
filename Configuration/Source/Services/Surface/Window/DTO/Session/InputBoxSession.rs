//! # Window::DTO::Session::InputBoxSession: the observable state of a live input-box controller session (`window.createInputBox`)
//!
//! ## Contract
//!
//! - `SessionInputBoxSession` is the observable state of a live input-box
//!   controller session (`window.createInputBox`): `ID`, `Value`, `Title`,
//!   `PlaceHolder`, `Prompt`, `Password`, `ValidationMessage`, `Severity`, plus
//!   the optional live-controller `ValueSelection` and `Busy`.
//! - `ValueSelection` is the current `[start, end]` character-offset pair (VS
//!   Code `InputBox.valueSelection`) and serializes as a two-number JSON array
//!   under `valueSelection`; `Busy` is the controller's busy flag and
//!   serializes as a boolean under `busy`. Both are additive `Option` fields
//!   and omitted while `None`, so a snapshot without them keeps the historic
//!   wire shape (mechanism: `#[serde(skip_serializing_if =
//!   "Option::is_none")]`).
//!
//! ## Limits
//!
//! - Does not clamp `ValueSelection` to `Value`: the controller owns the text
//!   and decides how an out-of-range selection is presented.
//! - Does not drive the input box: the window provider stores the snapshot and
//!   the Sky bridge applies it to the live widget.

/// The observable state of a live input-box controller session
/// (`window.createInputBox`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SessionInputBoxSession {
	/// The host-assigned session identifier.
	#[serde(rename = "id", alias = "iD")]
	pub ID: u32,

	/// The current value.
	pub Value: String,

	/// The session's title.
	pub Title: Option<String>,

	/// The session's placeholder.
	pub PlaceHolder: Option<String>,

	/// The session's prompt.
	pub Prompt: Option<String>,

	/// Whether the value is masked.
	pub Password: bool,

	/// The current validation message, when one is shown.
	pub ValidationMessage: Option<String>,

	/// The validation severity (VS Code `InputBoxValidationSeverity`).
	pub Severity: Option<u8>,

	/// The current selection range `[start, end]` (character offsets inside
	/// `Value`), or `None` when the session reports no selection.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ValueSelection: Option<(u32, u32)>,

	/// Whether the input box is busy (for example while validating), or
	/// `None` when the session reports no busy flag.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Busy: Option<bool>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
