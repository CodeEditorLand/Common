//! # Workspace::DTO::TextDiff: workspace.getTextDiff option and result DTOs

/// Options for `workspace.getTextDiff`.
pub mod TextDiffOptions;

/// One character-level change within a `TextDiffChange::Struct`.
pub mod TextDiffInnerChange;

/// One line-level change between two documents.
pub mod TextDiffChange;

/// One detected text move between two documents.
pub mod TextDiffMove;

/// Completion information for one text-diff computation.
pub mod TextDiffComplete;

/// The complete result of `workspace.getTextDiff`.
pub mod TextDiffResponse;
