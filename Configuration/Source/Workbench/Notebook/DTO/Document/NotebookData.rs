//! # Notebook::DTO::Document::NotebookData: A whole notebook's data

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A whole notebook's data.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The notebook's cells.
	pub Cells:Vec<super::super::Cell::NotebookCellData::Struct>,

	/// The notebook's metadata.
	pub Metadata:Option<Value>,
}
