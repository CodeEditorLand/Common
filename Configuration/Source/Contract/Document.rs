//! # Document: the document service namespace
//!
//! ## Contract
//!
//! - Declares `Apply`, `DTO`, `Open`, `Provider`, `Save`, `SaveAll` and
//!   `SaveAs`.
//! - Declares the `DTO` child owning the document content-change and
//!   open-document metadata shapes.
//! - `MUST NOT` add a second document store: every effect in this context
//!   reaches documents through `Provider::Trait` (mechanism: each effect takes
//!   `Arc<dyn Provider::Trait>`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Document::Provider` owns the
//!   document lifecycle contract and its refusals.
//!
//! Schema index: `Document` declares the `Document` namespace and its children.

/// Effect constructor for applying incremental changes to a document.
pub mod Apply;

/// Document content-change and open-document metadata DTOs.
pub mod DTO;

/// Effect constructor for opening a document.
pub mod Open;

/// Trait for managing document lifecycle and content.
pub mod Provider;

/// Effect constructor for saving a single document.
pub mod Save;

/// Effect constructor for saving all open documents.
pub mod SaveAll;

/// Effect constructor for saving a document with a new name.
pub mod SaveAs;
