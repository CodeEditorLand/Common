//! # UserInterface::DTO::SaveDialog: options for a file save dialog
//!
//! ## Contract
//!
//! - `Struct` flattens the shared `Dialog::Struct` base into `Base` and adds no
//!   field of its own.
//! - `MUST` place the base fields at the top level, not nested under `Base`
//!   (mechanism: `#[serde(flatten)]`).
//!
//! ## Limits
//!
//! - Does not carry save-specific options today: only `Base` exists.
//! - Does not validate the options or run the dialog: the dialog provider owns
//!   both.

use serde::{Deserialize, Serialize};

use super::Dialog;

/// Options for a "Save" file dialog: the shared `Dialog::Struct` base.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The base options common to all file dialogs.
	#[serde(flatten)]
	pub Base:Dialog::Struct,
}
