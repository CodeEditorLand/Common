//! # TextEditDTO
//!
//! ## What this is
//!
//! A serializable text edit, analogous to `vscode.TextEdit`: the range to
//! replace and the new text. The building block for formatting and workspace
//! edits.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the applier owns
//!   range validation.

use serde::{Deserialize, Serialize};

use super::Range;

/// A serializable struct representing a text edit, analogous to
/// `vscode.TextEdit`. It is the fundamental building block for formatting edits
/// and workspace edits.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The range of text to be replaced.
	pub Range:Range::Struct,

	/// The new text to be inserted.
	pub NewText:String,
}
