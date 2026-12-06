//! # TextEditDTO
//!
//! Defines the Data Transfer Object for representing a single text edit
//! operation.
//!
//! Exports: `Struct`.

use serde::{Deserialize, Serialize};

use super::Range::Struct::Range::Struct;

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
