//! # Configuration DTO Module
//!
//! Aggregates the Data Transfer Objects (DTOs) related to the Configuration
//! service.
//!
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
