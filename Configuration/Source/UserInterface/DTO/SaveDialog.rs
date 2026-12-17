//! # SaveDialog::Struct
//!
//! ## What this is
//!
//! The serializable options for a file save dialog: it flattens the shared
//! `Dialog::Struct` base and can gain save-specific properties later.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the dialog
//!   provider owns validation.

use serde::{Deserialize, Serialize};

use super::Dialog;

/// A serializable struct that holds all configuration options for a "Save"
/// file dialog. It flattens the shared `Dialog::Struct` and can be extended
/// with save-specific properties in the future.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The base options common to all file dialogs.
	#[serde(flatten)]
	pub Base:Dialog::Struct,
}
