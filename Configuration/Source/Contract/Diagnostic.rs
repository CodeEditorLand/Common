//! # Diagnostic: the diagnostic service namespace
//!
//! ## Contract
//!
//! - Declares `Clear`, `GetAll`, `Manager` and `Set`.
//! - Declares the `DTO` child owning the diagnostic-collection shapes.
//! - `MUST NOT` add a second diagnostic store: every effect in this context
//!   reaches diagnostics through `Manager::DiagnosticManager` (mechanism: each
//!   effect takes `Arc<dyn Manager::DiagnosticManager>`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Diagnostic::Manager` owns the
//!   diagnostics contract and its refusals.
//!
//! Schema index: `Diagnostic` declares the `Diagnostic` namespace and its
//! children.

/// Effect constructor for clearing all diagnostics of one owner.
#[path = "Diagnostic/Clear.rs"]
pub mod Clear;

/// Diagnostic-collection and change-event DTOs.
#[path = "Diagnostic/DTO.rs"]
pub mod DTO;

/// Effect constructor for retrieving all diagnostics, optionally filtered by
/// resource URI.
#[path = "Diagnostic/GetAll.rs"]
pub mod GetAll;

/// Trait for managing document diagnostics.
#[path = "Diagnostic/Manager.rs"]
pub mod Manager;

/// Effect constructor for setting an owner's diagnostics across resources.
#[path = "Diagnostic/Set.rs"]
pub mod Set;
