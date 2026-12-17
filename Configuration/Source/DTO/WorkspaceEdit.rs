//! # DTO::WorkspaceEdit: a batch of changes across the workspace
//!
//! ## What this is
//!
//! A serializable workspace edit, analogous to `vscode.WorkspaceEdit`: a
//! camelCase struct holding text edits grouped by resource URI.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the applier
//!   owns validation of the URIs and edits.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A batch of changes applied across multiple files in the workspace.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// A list of text edits to apply, grouped by resource URI.
	/// The structure is `[ [uri_dto, [text_edit_dto, ...]], ... ]`
	pub Edits:Vec<(Value, Vec<Value>)>,
}
