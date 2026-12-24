//! # Workspace::DTO::Search: workspace file and text search query, option and result DTOs
//!
//! ## Contract
//!
//! - Declares three category routers and re-exports each so `Search::<Child>`
//!   keeps naming every DTO directly:
//!   - `Shared`: `SearchOptions` (options common to file and text search).
//!   - `FileSearch`: `FindFiles2Options`, `ExcludeSettingOptions`,
//!     `FileSearchQuery` and `FileSearchOptions`.
//!   - `TextSearch`: `TextSearchQuery`, `TextSearchPreviewOptions`,
//!     `TextSearchOptions`, `TextSearchResult` and `TextSearchComplete`.
//! - `MUST NOT` hold any executable definition in this file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its shape.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Shared;

pub mod FileSearch;

pub mod TextSearch;

pub use Shared::*;

pub use FileSearch::*;

pub use TextSearch::*;
