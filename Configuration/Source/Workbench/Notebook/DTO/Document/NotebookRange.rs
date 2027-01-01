//! # Notebook::DTO::Document::NotebookRange: NotebookRange

#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DocumentNotebookRange {

	/// The first cell index.
	pub Start:u32,

	/// The exclusive end cell index.
	pub End:u32,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
