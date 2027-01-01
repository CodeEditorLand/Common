//! # Document: the document service namespace
//!
//! ## Contract
//!
//! - Declares `Apply`, `DTO`, `Open`, `Provider`, `Save`, `SaveAll` and
//!   `SaveAs`.
//! - Declares the `DTO` child owning the document content-change and
//!   open-document metadata shapes.
//! - `MUST NOT` add a second document store: every effect in this context
//!   reaches documents through `Provider::DocumentProviderTrait` (mechanism:
//!   each effect takes `Arc<dyn Provider::DocumentProviderTrait>`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Document::Provider` owns the
//!   document lifecycle contract and its refusals.
//!
//! Schema index: `Document` declares the `Document` namespace and its children.

/// Effect constructor for applying incremental changes to a document.
#[path = "Document/Apply.rs"]
pub mod Apply;

/// Document content-change and open-document metadata DTOs.
#[path = "Document/DTO.rs"]
pub mod DTO;

/// Effect constructor for opening a document.
#[path = "Document/Open.rs"]
pub mod Open;

/// Trait for managing document lifecycle and content.
#[path = "Document/Provider.rs"]
pub mod Provider;

/// Effect constructor for saving a single document.
#[path = "Document/Save.rs"]
pub mod Save;

/// Effect constructor for saving all open documents.
#[path = "Document/SaveAll.rs"]
pub mod SaveAll;

/// Effect constructor for saving a document with a new name.
#[path = "Document/SaveAs.rs"]
pub mod SaveAs;
