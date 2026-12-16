//! # Document Service
//!
//! Defines the abstract contract for the Document service, responsible for
//! managing the lifecycle and content of text documents. Includes the provider
//! trait and `Action::Struct` constructors for all document operations.
//!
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
