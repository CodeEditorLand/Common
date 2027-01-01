//! # UserInterface::DTO::Dialog: options shared by the native file dialogs
//!
//! ## Contract
//!
//! - `DTODialog` holds the fields common to `ShowOpenDialog` and
//!   `ShowSaveDialog`: `Title`, `DefaultPath` and `FilterList`.
//! - `MUST` serialize the fields `camelCase` and omit every `Option` field that
//!   is `None` (mechanism: `#[serde(rename_all = "camelCase")]` and
//!   `#[serde(skip_serializing_if = "Option::is_none")]`).
//! - `FilterList` accepts the Electron-style `filters` spelling as a
//!   deserialization alias (`#[serde(alias = "filters")]`), so the
//!   workbench-originated dialog path's `{ filters: [...] }` options reach the
//!   same field as `{ filterList: [...] }`.
//! - `MUST` stay the shared base: `OpenDialog::DTOOpenDialog` and
//!   `SaveDialog::DTOSaveDialog` flatten it with `#[serde(flatten)]`.
//!
//! ## Limits
//!
//! - Does not validate a title, path or filter: the dialog provider owns
//!   validation.
//! - Does not match a file name against `FilterList`: `FileFilter` carries the
//!   display name and extensions, and the provider performs the match.

/// Options shared by the native open and save file dialogs.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct DTODialog {
	/// The title of the dialog window.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Title: Option<String>,

	/// The default path that the dialog should open to.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub DefaultPath: Option<String>,

	/// A list of file filters that the user can select from.
	#[serde(skip_serializing_if = "Option::is_none")]
	#[serde(alias = "filters")]
	pub FilterList: Option<Vec<FileFilter::DTOFileFilter>>,
}

use serde::{Deserialize, Serialize};

use super::FileFilter;
