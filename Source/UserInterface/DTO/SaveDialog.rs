//! # SaveDialog::Struct
//!
//! Defines the Data Transfer Object for the options of a file save dialog.
//!
//! Exports: `Struct`.

use serde::{Deserialize, Serialize};

use super::Dialog::Struct;

/// A serializable struct that holds all configuration options for a "Save"
/// file dialog. It flattens the shared `Dialog::Struct` and can be extended
/// with save-specific properties in the future.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The base options common to all file dialogs.
	#[serde(flatten)]
	pub Base:DialogOptionsDTO,
}
