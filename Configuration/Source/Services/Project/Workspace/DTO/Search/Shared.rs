//! # Workspace::DTO::Search::Shared: search options shared by file and text search
//!
//! ## Contract
//!
//! - Declares the `Shared` child of `Search`: `SearchOptions`; read from
//!   `Search/SearchOptions.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaf owns the shape.

/// Options common to file and text search.
#[path = "SearchOptions.rs"]
pub mod SearchOptions;
