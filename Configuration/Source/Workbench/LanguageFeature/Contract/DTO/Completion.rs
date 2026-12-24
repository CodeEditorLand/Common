//! # LanguageFeature::DTO::Completion: completion request, item and list DTOs
//!
//! ## Contract
//!
//! - Declares the `Completion` children of `DTO`: `CompletionContext`,
//!   `CompletionItem` and `CompletionList`; each is read from
//!   `DTO/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the shapes.

/// DTO for completion request context (trigger kind, character).
#[path = "CompletionContext.rs"]
pub mod CompletionContext;

/// DTO for a single completion item.
#[path = "CompletionItem.rs"]
pub mod CompletionItem;

/// DTO for a list of completion results.
#[path = "CompletionList.rs"]
pub mod CompletionList;
