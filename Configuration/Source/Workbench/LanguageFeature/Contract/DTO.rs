//! # LanguageFeature::DTO: language-feature data transfer objects
//!
//! ## Contract
//!
//! - Schema index: declares the `DTO` namespace and its three category routers,
//!   each re-exported so `DTO::<Child>` keeps every old path:
//!   - `Completion`: `CompletionContext`, `CompletionItem`, `CompletionList`.
//!   - `Span`: `HoverResult`, `MarkdownString`, `Location`, `Position`,
//!     `Range`, `TextEdit`.
//!   - `Language`: `LanguageStatusItem`, `ProviderType`, `SemanticTokenLegend`,
//!     `SyntaxHighlighting`.
//! - `MUST NOT` define items here; each child owns its serializable shape and
//!   refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child DTO owns its fields.

pub mod Completion;

pub mod Span;

pub mod Language;

pub use Completion::*;
pub use Span::*;
pub use Language::*;
