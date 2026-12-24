//! # Notebook::DTO::Cell::NotebookCellOutput: One notebook cell output

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One notebook cell output.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The output's items.
	pub Items:Vec<super::NotebookCellOutputItem::Struct>,

	/// The output's metadata.
	pub Metadata:Option<Value>,
}
