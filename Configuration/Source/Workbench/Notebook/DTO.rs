//! # Notebook::DTO: notebook data transfer objects
//!
//! ## Contract
//!
//! - `Cell::NotebookCellKind::CellNotebookCellKind`,
//!   `Cell::NotebookCellExecutionState::CellNotebookCellExecutionState` and
//!   `Document::NotebookControllerAffinity::DocumentNotebookControllerAffinity`:
//!   fixed discriminant enums mirroring VS Code's notebook enums.
//! - `Document::NotebookRange::DocumentNotebookRange`,
//!   `Cell::NotebookCellData::CellNotebookCellData`,
//!   `Document::NotebookData::DocumentNotebookData`,
//!   `Cell::NotebookCellOutput::CellNotebookCellOutput` and
//!   `Cell::NotebookCellOutputItem::CellNotebookCellOutputItem`: serializable
//!   shapes for the `notebooks` namespace, fields serialised `camelCase`.
//! - `Cell::NotebookCell::CellNotebookCell` and
//!   `Document::NotebookDocument::DocumentNotebookDocument`: the live
//!   notebook-document shapes.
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

/// notebook cell, output and execution-state DTOs
pub mod Cell;

/// notebook document, range and controller DTOs
pub mod Document;
