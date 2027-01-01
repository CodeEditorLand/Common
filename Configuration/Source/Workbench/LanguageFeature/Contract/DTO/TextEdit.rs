//! # LanguageFeature::DTO::TextEdit: a range and its replacement text
//!
//! ## Contract
//!
//! - `DTOTextEdit`: serializable text edit analogous to `vscode.TextEdit`, with
//!   camelCase wire keys.
//!
//! ## Limits
//!
//! - Nothing at this level: serializable data struct; the applier owns range
//!   validation.

/// A serializable struct representing a text edit, analogous to
/// `vscode.TextEdit`. It is the fundamental building block for formatting edits
/// and workspace edits.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DTOTextEdit {
	/// The range of text to be replaced.
	pub Range: Range::DTORange,

	/// The new text to be inserted.
	pub NewText: String,
}

use serde::{Deserialize, Serialize};

use super::Range;
