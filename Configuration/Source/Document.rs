//! # Document Service
//!
//! ## What this is
//!
//! The module interface for the Document service contract: the `Provider`
//! trait and the `Apply`, `Open`, `Save`, `SaveAll` and `SaveAs`
//! constructors; it declares the `Document` namespace and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Document::Provider`
//!   owns the document lifecycle contract and its refusals.
//! Schema index: `Document` declares the `Document` namespace and its children.

/// Effect constructor for applying incremental changes to a document.
pub mod Apply;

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
