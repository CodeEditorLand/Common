//! # LanguageFeature::DTO::Span: position, range, location and hover DTOs
//!
//! ## Contract
//!
//! - Declares the `Span` children of `DTO`: `HoverResult`, `MarkdownString`,
//!   `Location`, `Position`, `Range` and `TextEdit`; each is read from
//!   `DTO/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the shapes.

/// DTO for hover result contents.
#[path = "HoverResult.rs"]
pub mod HoverResult;

/// DTO for markdown-formatted strings in tooltips.
#[path = "MarkdownString.rs"]
pub mod MarkdownString;

/// DTO for a source-code location (URI + range).
#[path = "Location.rs"]
pub mod Location;

/// DTO for a zero-based position in a document.
#[path = "Position.rs"]
pub mod Position;

/// DTO for a range between two positions in a document.
#[path = "Range.rs"]
pub mod Range;

/// DTO for a single text edit (range + replacement text).
#[path = "TextEdit.rs"]
pub mod TextEdit;
