//! # UserInterface::DTO::FileFilter: one selectable filter in a file dialog
//!
//! ## Contract
//!
//! - `DTOFileFilter` holds one filter entry: `Name` (the display label) and
//!   `ExtensionList` (the extensions it admits).
//! - `MUST` serialize both fields `camelCase` and keep them unconditionally:
//!   neither is an `Option` and neither carries a skip attribute.
//! - `ExtensionList` accepts the Electron-style `extensions` spelling as a
//!   deserialization alias (`#[serde(alias = "extensions")]`), so
//!   workbench-originated `{ name, extensions }` filters deserialize into the
//!   same field as `{ name, extensionList }`.
//!
//! ## Limits
//!
//! - Does not match a file name against `ExtensionList`: the dialog provider
//!   owns filter matching.

/// One selectable filter in a file dialog's "files of type" dropdown.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DTOFileFilter {
	/// The human-readable name of the filter (e.g., "Image Files").
	pub Name: String,

	/// A list of file extensions associated with this filter (e.g., `["jpg",
	/// "png"]`).
	#[serde(alias = "extensions")]
	pub ExtensionList: Vec<String>,
}

use serde::{Deserialize, Serialize};
