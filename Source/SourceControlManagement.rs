//! # SourceControlManagement Service
//!
//! Defines the abstract contract for the Source Control Management service,
//! responsible for integrating with version control systems like Git.
//!
//! Schema index: `SourceControlManagement` declares the
//! `SourceControlManagement` namespace and its children.

/// DTOs for the Source Control Management API.
pub mod DTO;

/// Trait for source control management (VCS integration).
pub mod Provider;
