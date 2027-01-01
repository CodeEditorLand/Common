//! # UserInterface::DTO::SaveDialog: options for a file save dialog
//!
//! ## Contract
//!
//! - `DTOSaveDialog` flattens the shared `Dialog::DTODialog` base into `Base`
//!   and adds `SaveLabel` (the ext-host `saveLabel` button label).
//! - `MUST` place the base fields at the top level, not nested under `Base`
//!   (mechanism: `#[serde(flatten)]`).
//!
//! ## Limits
//!
//! - Does not carry save-specific options beyond `SaveLabel`: only `Base` and
//!   that label exist.
//! - Does not validate the options or run the dialog: the dialog provider owns
//!   both.

/// Options for a "Save" file dialog: the shared `Dialog::DTODialog` base plus
/// the save-button label.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DTOSaveDialog {
	/// The base options common to all file dialogs.
	#[serde(flatten)]
	pub Base: Dialog::DTODialog,

	/// The label of the dialog's save/confirm button (ext-host `saveLabel`).
	#[serde(skip_serializing_if = "Option::is_none")]
	pub SaveLabel: Option<String>,
}

use serde::{Deserialize, Serialize};

use super::Dialog;
