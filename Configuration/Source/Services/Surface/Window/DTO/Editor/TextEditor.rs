//! # Window::DTO::Editor::TextEditor: One text editor's observable state

/// One text editor's observable state.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EditorTextEditor {
	/// The URI of the edited document.
	#[serde(
		rename = "documentUri",
		alias = "documentURI",
		with = "URLSerializationHelper"
	)]
	pub DocumentURI: Url,

	/// The view column the editor occupies.
	pub ViewColumn: u32,

	/// Whether this editor is active.
	pub IsActive: bool,

	/// Whether this editor is visible.
	pub IsVisible: bool,

	/// The editor's selections as opaque DTOs.
	pub Selections: Vec<Value>,

	/// The editor's options as an opaque DTO.
	pub Options: Value,

	/// The editor's visible ranges as opaque DTOs.
	pub VisibleRanges: Vec<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::Utility::URLSerializationHelper;
