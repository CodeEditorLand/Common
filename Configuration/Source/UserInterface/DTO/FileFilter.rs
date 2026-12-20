//! # UserInterface::DTO::FileFilter: one selectable filter in a file dialog
//!
//! ## Contract
//!
//! - `Struct` holds one filter entry: `Name` (the display label) and
//!   `ExtensionList` (the extensions it admits).
//! - `MUST` serialize both fields `camelCase` and keep them unconditionally:
//!   neither is an `Option` and neither carries a skip attribute.
//!
//! ## Limits
//!
//! - Does not match a file name against `ExtensionList`: the dialog provider
//!   owns filter matching.

use serde::{Deserialize, Serialize};

/// One selectable filter in a file dialog's "files of type" dropdown.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {

	/// The human-readable name of the filter (e.g., "Image Files").
	pub Name:String,

	/// A list of file extensions associated with this filter (e.g., `["jpg",
	/// "png"]`).
	pub ExtensionList:Vec<String>,
}
