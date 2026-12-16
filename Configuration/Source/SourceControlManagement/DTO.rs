//! # SourceControlManagement DTO Module
//!
//! Aggregates the Data Transfer Objects (DTOs) related to the Source Control
//! Management API.
//!
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// DTO for creating a new source control instance.
pub mod Create;

/// DTO for a source control group.
pub mod Group;

/// DTO for updating a source control group.
pub mod GroupUpdate;

/// DTO for input box state in SCM views.
pub mod InputBox;

/// DTO for a source control management provider.
pub mod Provider;

/// DTO for a source control resource (file change).
pub mod Resource;

/// DTO for updating an existing source control instance.
pub mod Update;
