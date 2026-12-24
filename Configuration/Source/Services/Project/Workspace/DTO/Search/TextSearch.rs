//! # Workspace::DTO::Search::TextSearch: text-search query, option and result DTOs
//!
//! ## Contract
//!
//! - Declares the `TextSearch` children of `Search`: `TextSearchQuery`,
//!   `TextSearchPreviewOptions`, `TextSearchOptions`, `TextSearchResult` and
//!   `TextSearchComplete`; each is read from `Search/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the shapes.

/// The parameters of one text-search query.
#[path = "TextSearchQuery.rs"]
pub mod TextSearchQuery;

#[path = "TextSearchPreviewOptions.rs"]
pub mod TextSearchPreviewOptions;

/// Options for one text search.
#[path = "TextSearchOptions.rs"]
pub mod TextSearchOptions;

/// One text-search result.
#[path = "TextSearchResult.rs"]
pub mod TextSearchResult;

/// Completion information for one text search.
#[path = "TextSearchComplete.rs"]
pub mod TextSearchComplete;
