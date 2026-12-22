//! # Workspace: the workspace service contract
//!
//! ## Contract
//!
//! - Declares the `Workspace` namespace and its children: the `Provider` and
//!   `EditApplier` traits, and the effect constructors `ApplyEdit`,
//!   `ConfigurationPath`, `FindFiles`, `FolderInfo`, `FoldersInfo`, `Name`,
//!   `OpenFile`, `RequestTrust` and `Trusted`.
//! - Declares the `DTO` child owning the typed workspace-folder,
//!   file-operation, text-diff and `findFiles2` shapes.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Workspace::Provider` and
//!   `Workspace::EditApplier` own their contracts and refusals.
//!
//! Schema index: `Workspace` declares the `Workspace` namespace and its
//! children.

/// Effect constructor for applying a workspace edit.
pub mod ApplyEdit;

/// Effect constructor for reading the workspace configuration path.
pub mod ConfigurationPath;

/// Typed workspace folder, file-operation and text-diff DTOs.
pub mod DTO;

/// Trait for applying a batch edit across the workspace.
pub mod EditApplier;

/// Effect constructor for finding files in the workspace.
pub mod FindFiles;

/// Effect constructor for the folder containing a URI.
pub mod FolderInfo;

/// Effect constructor for every open workspace folder.
pub mod FoldersInfo;

/// Effect constructor for the workspace name.
pub mod Name;

/// Effect constructor for opening a file in an editor.
pub mod OpenFile;

/// Trait for querying and managing the workspace.
pub mod Provider;

/// Effect constructor for requesting workspace trust.
pub mod RequestTrust;

/// Effect constructor for reading the workspace trust state.
pub mod Trusted;
