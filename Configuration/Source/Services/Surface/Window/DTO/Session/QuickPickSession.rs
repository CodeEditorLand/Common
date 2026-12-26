//! # Window::DTO::Session::QuickPickSession: The observable state of a live quick-pick controller session

/// The observable state of a live quick-pick controller session
/// (`window.createQuickPick`).
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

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

use serde::{Deserialize, Serialize};

use serde_json::Value;

use url::Url;

use crate::Utility::URLSerializationHelper;
