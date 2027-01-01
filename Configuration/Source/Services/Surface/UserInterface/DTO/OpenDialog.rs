//! # UserInterface::DTO::OpenDialog: options for a file open dialog
//!
//! ## Contract
//!
//! - `DTOOpenDialog` flattens the shared `Dialog::DTODialog` base into `Base`
//!   and adds `CanSelectMany`, `CanSelectFolders`, `CanSelectFiles`,
//!   `OpenLabel` (the ext-host `openLabel` button label) and `Properties` (the
//!   Electron-style property strings such as `openDirectory` and
//!   `multiSelections` sent by the workbench-originated dialog path).
//! - `MUST` serialize the three flags, `OpenLabel` and `Properties` `camelCase`
//!   and omit each when it is `None` (mechanism: `#[serde(rename_all =
//!   "camelCase")]` and `#[serde(skip_serializing_if = "Option::is_none")]`).
//! - `MUST` place the base fields at the top level, not nested under `Base`
//!   (mechanism: `#[serde(flatten)]`).
//!
//! ## Limits
//!
//! - Does not validate the options or run the dialog: the dialog provider owns
//!   both.

/// Options for an "Open" file dialog: the shared base, selection flags and the
/// open-button label.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DTOOpenDialog {
	/// The base options common to all file dialogs.
	#[serde(flatten)]
	pub Base: Dialog::DTODialog,

	/// If `true`, the user can select multiple files or folders.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CanSelectMany: Option<bool>,

	/// If `true`, the dialog allows the user to select folders instead of
	/// files.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CanSelectFolders: Option<bool>,

	/// If `true`, the dialog allows the user to select files.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub CanSelectFiles: Option<bool>,

	/// The label of the dialog's open/confirm button (ext-host `openLabel`).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub OpenLabel: Option<String>,

	/// Electron-style open-dialog property strings (for example
	/// `openDirectory` or `multiSelections`); the dialog provider maps them to
	/// the `CanSelect*` flags when the explicit flags are absent.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Properties: Option<Vec<String>>,
}

use serde::{Deserialize, Serialize};

use super::Dialog;
