//! # SourceControlManagement: the source-control service interface
//!
//! ## Contract
//!
//! - Schema index: declares the `SourceControlManagement` namespace and its
//!   `DTO` and `Provider` children only.
//! - `MUST NOT` define items here; `SourceControlManagement::Provider` owns the
//!   VCS contract and its refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file;
//!   `SourceControlManagement::Provider` owns the VCS contract and its
//!   refusals.

/// DTOs for the Source Control Management API.
pub mod DTO;

/// Trait for source control management (VCS integration).
pub mod Provider;
