//! # Notebook::DTO::Cell::NotebookCellOutputItem: One item of notebook cell output

/// One item of notebook cell output.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CellNotebookCellOutputItem {
	/// The output item's MIME type.
	#[serde(rename = "mime", alias = "mIME")]
	pub MIME: String,

	/// The output item's data, base64-encoded when binary.
	pub Value: String,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
