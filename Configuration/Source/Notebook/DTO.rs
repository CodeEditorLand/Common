//! # Notebook::DTO: notebook data transfer objects
//!
//! ## Contract
//!
//! - `NotebookCellKind`, `NotebookCellExecutionState` and
//!   `NotebookControllerAffinity`: fixed discriminant enums mirroring VS Code's
//!   notebook enums.
//! - `NotebookRange`, `NotebookCellData`, `NotebookData`, `NotebookCellOutput`
//!   and `NotebookCellOutputItem`: serializable shapes for the `notebooks`
//!   namespace, fields serialised `camelCase`.
//! - `NotebookCell` and `NotebookDocument`: the live notebook-document shapes.
//! - `MUST NOT` renumber the enums: Cocoon reads the discriminants as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate notebook cell metadata or output MIME payloads: they
//!   stay opaque `Value`s or strings.
//! - Does not model notebook events; they cross the Sky event channel.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Whether a notebook cell is markup or code.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum NotebookCellKind {
	/// A markup cell.
	Markup = 1,

	/// A code cell.
	Code = 2,
}

/// The execution state of a notebook cell.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum NotebookCellExecutionState {
	/// The cell is idle.
	Idle = 1,

	/// The cell is pending execution.
	Pending = 2,

	/// The cell is executing.
	Executing = 3,
}

/// The affinity a notebook controller has for a notebook.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum NotebookControllerAffinity {
	/// The default affinity.
	Default = 1,

	/// The preferred affinity.
	Preferred = 2,
}

/// A half-open range of notebook cells.
#[derive(
	Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq,
)]
#[serde(rename_all = "camelCase")]
pub struct NotebookRange {
	/// The first cell index.
	pub Start:u32,

	/// The exclusive end cell index.
	pub End:u32,
}

/// One notebook cell's data.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NotebookCellData {
	/// The cell's kind.
	pub Kind:NotebookCellKind,

	/// The cell's source text.
	pub Value:String,

	/// The cell's language identifier.
	pub LanguageID:String,

	/// The cell's optional metadata.
	pub Metadata:Option<Value>,

	/// The cell's optional outputs.
	pub Outputs:Option<Vec<NotebookCellOutput>>,

	/// The cell's optional execution summary.
	pub ExecutionSummary:Option<Value>,
}

/// A whole notebook's data.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NotebookData {
	/// The notebook's cells.
	pub Cells:Vec<NotebookCellData>,

	/// The notebook's metadata.
	pub Metadata:Option<Value>,
}

/// One notebook cell output.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NotebookCellOutput {
	/// The output's items.
	pub Items:Vec<NotebookCellOutputItem>,

	/// The output's metadata.
	pub Metadata:Option<Value>,
}

/// One item of notebook cell output.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NotebookCellOutputItem {
	/// The output item's MIME type.
	pub Mime:String,

	/// The output item's data, base64-encoded when binary.
	pub Value:String,
}

/// One live notebook cell.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NotebookCell {
	/// The cell's zero-based index.
	pub Index:u32,

	/// The cell's kind.
	pub Kind:Option<NotebookCellKind>,

	/// The URI of the cell's backing text document.
	pub DocumentURI:String,

	/// The cell's metadata.
	pub Metadata:Option<Value>,

	/// The cell's execution summary.
	pub ExecutionSummary:Option<Value>,
}

/// One live notebook document.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NotebookDocument {
	/// The notebook's URI.
	pub URI:String,

	/// The notebook's type.
	pub NotebookType:String,

	/// The notebook's version.
	pub Version:i32,

	/// The notebook's cells.
	pub Cells:Vec<NotebookCell>,

	/// The notebook's metadata.
	pub Metadata:Option<Value>,
}
