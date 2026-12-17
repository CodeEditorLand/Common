//! # Configuration DTO Module
//!
//! ## What this is
//!
//! The module interface for Data Transfer Objects of the Configuration
//! service; it declares the `DTO` namespace and its `Initialization`,
//! `InspectResult`, `Overrides`, `Scope` and `Target` children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; each child owns its
//!   shape and refusals.
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// DTO for initializing configuration values.
pub mod Initialization;

/// DTO for the result of a configuration inspection.
pub mod InspectResult;

/// DTO for specifying configuration overrides (resource, language scopes).
pub mod Overrides;

/// Enum for configuration scope (Default, User, Workspace, etc.).
pub mod Scope;

/// Enum for identifying the target of a configuration update.
pub mod Target;
