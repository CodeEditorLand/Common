//! # UserInterface::DTO::OpenDialog: options for a file open dialog
//!
//! ## Contract
//!
//! - `Struct` flattens the shared `Dialog::Struct` base into `Base` and adds
//!   `CanSelectMany`, `CanSelectFolders` and `CanSelectFiles`.
//! - `MUST` serialize the three flags `camelCase` and omit each when it is
//!   `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//! - `MUST` place the base fields at the top level, not nested under `Base`
//!   (mechanism: `#[serde(flatten)]`).
//!
//! ## Limits
//!
//! - Does not validate the options or run the dialog: the dialog provider owns
//!   both.

use serde::{Deserialize, Serialize};

use super::Dialog;

/// Options for an "Open" file dialog: the shared base plus the selection flags.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The base options common to all file dialogs.
	#[serde(flatten)]
	pub Base:Dialog::Struct,

	/// If `true`, the user can select multiple files or folders.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CanSelectMany:Option<bool>,

	/// If `true`, the dialog allows the user to select folders instead of
	/// files.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CanSelectFolders:Option<bool>,

	/// If `true`, the dialog allows the user to select files.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CanSelectFiles:Option<bool>,
}
