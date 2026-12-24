//! # Notebook::DTO::Cell::NotebookCellOutputItem: One item of notebook cell output

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One item of notebook cell output.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The output item's MIME type.
	pub Mime:String,

	/// The output item's data, base64-encoded when binary.
	pub Value:String,
}
