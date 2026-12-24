//! # Workspace::Effects: workspace edit and trust effects
//!
//! Router for the workspace edit and trust children; each child owns its
//! contract.

/// Effect constructor for applying a workspace edit.
#[path = "ApplyEdit.rs"]
pub mod ApplyEdit;

/// Trait for applying a batch edit across the workspace.
#[path = "EditApplier.rs"]
pub mod EditApplier;

/// Effect constructor for requesting workspace trust.
#[path = "RequestTrust.rs"]
pub mod RequestTrust;

/// Effect constructor for reading the workspace trust state.
#[path = "Trusted.rs"]
pub mod Trusted;
