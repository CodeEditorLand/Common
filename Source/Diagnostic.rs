//! # Diagnostic Service
//!
//! Defines the abstract contract for the Diagnostic service, responsible for
//! managing problems like errors and warnings detected in the workspace.
//! Includes the manager trait and `Action::Struct` constructors for all
//! diagnostic operations.
//!
//! Schema index: `Diagnostic` declares the `Diagnostic` namespace and its
//! children.

/// Effect constructor for clearing all diagnostics of one owner.
pub mod Clear;

/// Effect constructor for retrieving all diagnostics.
pub mod GetAll;

/// Trait for managing document diagnostics.
pub mod Manager;

/// Effect constructor for setting diagnostics on a document.
pub mod Set;
