//! # Notebook::DTO::Cell::NotebookCell: One live notebook cell

/// One live notebook cell.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CellNotebookCell {
	/// The cell's zero-based index.
	pub Index: u32,

	/// The cell's kind.
	pub Kind: Option<super::NotebookCellKind::CellNotebookCellKind>,

	/// The URI of the cell's backing text document.
	#[serde(rename = "documentUri", alias = "documentURI")]
	pub DocumentURI: String,

	/// The cell's metadata.
	pub Metadata: Option<Value>,

	/// The cell's execution summary.
	pub ExecutionSummary: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
