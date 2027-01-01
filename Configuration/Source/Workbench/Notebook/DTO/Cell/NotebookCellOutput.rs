//! # Notebook::DTO::Cell::NotebookCellOutput: One notebook cell output

/// One notebook cell output.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CellNotebookCellOutput {

	/// The output's items.
	pub Items:Vec<super::NotebookCellOutputItem::CellNotebookCellOutputItem>,

	/// The output's metadata.
	pub Metadata:Option<Value>,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
