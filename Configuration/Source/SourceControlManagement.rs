//! # SourceControlManagement Service
//!
//! ## What this is
//!
//! The module interface for the Source Control Management service contract,
//! which integrates with version control systems like Git; it declares the
//! `SourceControlManagement` namespace and its `DTO` and `Provider` children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file;
//!   `SourceControlManagement::Provider` owns the VCS contract and its
//!   refusals.
//! Schema index: `SourceControlManagement` declares the
//! `SourceControlManagement` namespace and its children.

/// DTOs for the Source Control Management API.
pub mod DTO;

/// Trait for source control management (VCS integration).
pub mod Provider;
