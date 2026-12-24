//! # Library::Contract::Editor: editor-facing service contracts
//!
//! Router for the editor children; each child owns its contract.

/// Custom editor provider for domain-specific editor surfaces.
#[path = "CustomEditor.rs"]
pub mod CustomEditor;

/// Debug service contract (sessions, breakpoints, DAP messages).
#[path = "Debug.rs"]
pub mod Debug;

/// File decoration provider contract.
#[path = "Decoration.rs"]
pub mod Decoration;

/// Diagnostic manager for tracking and clearing document diagnostics.
#[path = "Diagnostic.rs"]
pub mod Diagnostic;

/// Document lifecycle service (open, save, apply changes).
#[path = "Document.rs"]
pub mod Document;
