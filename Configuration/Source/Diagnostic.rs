//! # Diagnostic Service
//!
//! ## What this is
//!
//! The module interface for the Diagnostic service contract: the `Manager`
//! trait and `Clear`, `GetAll`, `Set` constructors for workspace problems;
//! it declares the `Diagnostic` namespace and its children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `Diagnostic::Manager`
//!   owns the diagnostics contract and its refusals.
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
