//! # DTO::WorkspaceEdit: a batch of changes across the workspace
//!
//! A serializable struct representing a workspace edit, which is a batch of
//! changes that can include text edits and file operations (create, delete,
//! rename). This is analogous to `vscode.WorkspaceEdit`.
//!
//! Exports: `Struct`.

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
