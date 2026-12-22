//! # LanguageFeature::DTO: language-feature data transfer objects
//!
//! ## Contract
//!
//! - Schema index: declares the `DTO` namespace and its child DTO modules only.
//! - `MUST NOT` define items here; each child owns its serializable shape and
//!   refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child DTO owns its fields.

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

/// DTO for a language status item.
pub mod LanguageStatusItem;

/// DTO for a zero-based position in a document.
pub mod Position;

/// Enum for language feature provider types.
pub mod ProviderType;

/// DTO for a range between two positions in a document.
pub mod Range;

/// DTO for a single text edit (range + replacement text).
pub mod TextEdit;

/// DTOs for full-document syntax highlighting.
pub mod SyntaxHighlighting;
