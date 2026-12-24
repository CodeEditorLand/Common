//! # LanguageFeature::DTO::Language: language status, provider and syntax DTOs
//!
//! ## Contract
//!
//! - Declares the `Language` children of `DTO`: `LanguageStatusItem`,
//!   `ProviderType` and `SyntaxHighlighting`; each is read from
//!   `DTO/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the shapes.

/// DTO for a language status item.
#[path = "LanguageStatusItem.rs"]
pub mod LanguageStatusItem;

/// Enum for language feature provider types.
#[path = "ProviderType.rs"]
pub mod ProviderType;

/// DTOs for full-document syntax highlighting.
#[path = "SyntaxHighlighting.rs"]
pub mod SyntaxHighlighting;
