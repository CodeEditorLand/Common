//! # OpenDialog::Struct
//!
//! ## What this is
//!
//! The serializable options for a file open dialog: it flattens the shared
//! `Dialog::Struct` base and adds `CanSelectMany`, `CanSelectFolders` and
//! `CanSelectFiles`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the dialog
//!   provider owns validation.

use serde::{Deserialize, Serialize};

use super::Dialog;

/// A serializable struct that holds all configuration options for an "Open"
/// file dialog. It flattens the shared `Dialog::Struct` and adds properties
/// specific to opening files or folders.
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
