//! # LanguageFeature DTO Module
//!
//! ## What this is
//!
//! The module interface for Data Transfer Objects of the language feature
//! APIs (completions, hovers, symbols, positions, ranges, edits); it declares
//! the `DTO` namespace and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; each child owns its shape
//!   and refusals.
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// DTO for completion request context (trigger kind, character).
pub mod CompletionContext;

/// DTO for a single completion item.
pub mod CompletionItem;

/// DTO for a list of completion results.
pub mod CompletionList;

/// DTO for hover result contents.
pub mod HoverResult;

/// DTO for markdown-formatted strings in tooltips.
pub mod MarkdownString;

/// DTO for a source-code location (URI + range).
pub mod Location;

/// DTO for a zero-based position in a document.
pub mod Position;

/// Enum for language feature provider types.
pub mod ProviderType;

/// DTO for a range between two positions in a document.
pub mod Range;

/// DTO for a single text edit (range + replacement text).
pub mod TextEdit;
