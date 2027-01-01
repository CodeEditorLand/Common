//! # Notebook::DTO::Cell::NotebookCellData: One notebook cell's data

/// One notebook cell's data.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CellNotebookCellData {
	/// The cell's kind.
	pub Kind: super::NotebookCellKind::CellNotebookCellKind,

	/// The cell's source text.
	pub Value: String,

	/// The cell's language identifier.
	#[serde(rename = "languageId", alias = "languageID")]
	pub LanguageID: String,

	/// The cell's optional metadata.
	pub Metadata: Option<Value>,

	/// The cell's optional outputs.
	pub Outputs: Option<Vec<super::NotebookCellOutput::CellNotebookCellOutput>>,

	/// The cell's optional execution summary.
	pub ExecutionSummary: Option<Value>,
}

use serde::{Deserialize, Serialize};
use serde_json::Value;
