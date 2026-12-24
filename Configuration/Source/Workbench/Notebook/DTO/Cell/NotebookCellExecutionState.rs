//! # Notebook::DTO::Cell::NotebookCellExecutionState: The execution state of a notebook cell

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The execution state of a notebook cell.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Enum {
	/// The cell is idle.
	Idle = 1,

	/// The cell is pending execution.
	Pending = 2,

	/// The cell is executing.
	Executing = 3,
}
