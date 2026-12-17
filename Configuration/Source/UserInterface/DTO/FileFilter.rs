//! # UserInterface::DTO::FileFilter
//!
//! ## What this is
//!
//! One selectable filter in a native file dialog's "files of type" dropdown:
//! the display name and its file extensions.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the dialog
//!   provider owns filter matching.

use serde::{Deserialize, Serialize};

/// A serializable struct that represents a single selectable filter in a file
/// dialog's "files of type" dropdown.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The human-readable name of the filter (e.g., "Image Files").
	pub Name:String,

	/// A list of file extensions associated with this filter (e.g., `["jpg",

	/// "png"]`).
	pub ExtensionList:Vec<String>,
}
