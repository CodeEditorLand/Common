//! # UserInterface::DTO::Dialog
//!
//! ## What this is
//!
//! The shared options for native file dialogs (`ShowOpenDialog`,
//! `ShowSaveDialog`): optional title, default path and file filters.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the dialog
//!   provider owns validation.

use serde::{Deserialize, Serialize};

use super::FileFilter;

/// A serializable struct that holds common configuration options for native
/// file dialogs, such as `ShowOpenDialog` and `ShowSaveDialog`.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The title of the dialog window.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Title:Option<String>,

	/// The default path that the dialog should open to.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub DefaultPath:Option<String>,

	/// A list of file filters that the user can select from.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub FilterList:Option<Vec<FileFilter::Struct>>,
}
