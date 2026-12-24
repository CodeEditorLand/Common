//! # Workspace::DTO::Search::FileSearch: file-search query and option DTOs
//!
//! ## Contract
//!
//! - Declares the `FileSearch` children of `Search`: `FindFiles2Options`,
//!   `ExcludeSettingOptions`, `FileSearchQuery` and `FileSearchOptions`; each
//!   is read from `Search/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the shapes.

/// Options for `workspace.findFiles2`.
#[path = "FindFiles2Options.rs"]
pub mod FindFiles2Options;

/// Which exclude settings `findFiles2` follows.
#[path = "ExcludeSettingOptions.rs"]
pub mod ExcludeSettingOptions;

/// The parameters of one file-search query.
#[path = "FileSearchQuery.rs"]
pub mod FileSearchQuery;

/// Options for one file search.
#[path = "FileSearchOptions.rs"]
pub mod FileSearchOptions;
