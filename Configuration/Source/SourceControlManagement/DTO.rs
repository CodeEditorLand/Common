//! # SourceControlManagement::DTO: the SCM data transfer objects
//!
//! ## Contract
//!
//! - Schema index: declares the `DTO` namespace and its `Create`, `Group`,
//!   `GroupUpdate`, `InputBox`, `Provider`, `QuickDiff`, `Resource` and
//!   `Update` children only.
//! - `MUST NOT` define items here; each child owns its serializable shape and
//!   refusals.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its fields and
//!   refusals.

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

/// DTOs for quick-diff providers and results.
pub mod QuickDiff;

/// DTO for a source control resource (file change).
pub mod Resource;

/// DTO for updating an existing source control instance.
pub mod Update;
