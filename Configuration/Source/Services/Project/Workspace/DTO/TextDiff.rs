//! # Workspace::DTO::TextDiff: workspace.getTextDiff option and result DTOs

/// Options for `workspace.getTextDiff`.
#[path = "TextDiff/TextDiffOptions.rs"]
pub mod TextDiffOptions;

/// One character-level change within a
/// `TextDiffChange::TextDiffTextDiffChange`.
#[path = "TextDiff/TextDiffInnerChange.rs"]
pub mod TextDiffInnerChange;

/// One line-level change between two documents.
#[path = "TextDiff/TextDiffChange.rs"]
pub mod TextDiffChange;

/// One detected text move between two documents.
#[path = "TextDiff/TextDiffMove.rs"]
pub mod TextDiffMove;

/// Completion information for one text-diff computation.
#[path = "TextDiff/TextDiffComplete.rs"]
pub mod TextDiffComplete;

/// The complete result of `workspace.getTextDiff`.
#[path = "TextDiff/TextDiffResponse.rs"]
pub mod TextDiffResponse;
