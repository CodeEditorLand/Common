//! # Notebook::DTO::Document::NotebookDocument: One live notebook document

/// One live notebook document.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DocumentNotebookDocument {
	/// The notebook's URI.
	#[serde(rename = "uri", alias = "uRI")]
	pub URI: String,

	/// The notebook's type.
	pub NotebookType: String,

	/// The notebook's version.
	pub Version: i32,

	/// The notebook's cells.
	pub Cells: Vec<super::super::Cell::NotebookCell::CellNotebookCell>,

	/// The notebook's metadata.
	pub Metadata: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
