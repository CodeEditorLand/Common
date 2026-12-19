//! # Diagnostic: the diagnostic service namespace
//!
//! ## Contract
//!
//! - Declares `Clear`, `GetAll`, `Manager` and `Set`.
//! - `MUST NOT` add a second diagnostic store: every effect in this context
//!   reaches diagnostics through `Manager::Trait` (mechanism: each effect
//!   takes `Arc<dyn Manager::Trait>`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Diagnostic::Manager` owns the
//!   diagnostics contract and its refusals.
//!
//! Schema index: `Diagnostic` declares the `Diagnostic` namespace and its
//! children.

/// Effect constructor for clearing all diagnostics of one owner.
pub mod Clear;

/// Effect constructor for retrieving all diagnostics, optionally filtered by
/// resource URI.
pub mod GetAll;

/// Trait for managing document diagnostics.
pub mod Manager;

/// Effect constructor for setting an owner's diagnostics across resources.
pub mod Set;
