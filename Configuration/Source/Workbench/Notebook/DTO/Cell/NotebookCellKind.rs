//! # Notebook::DTO::Cell::NotebookCellKind: Whether a notebook cell is markup or code

/// Whether a notebook cell is markup or code.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum CellNotebookCellKind {

	/// A markup cell.
	Markup = 1,

	/// A code cell.
	Code = 2,
}

use serde::{Deserialize, Serialize};

use serde_json::Value;
