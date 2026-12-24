//! # Workspace::Queries: the workspace contract, DTO and query effects
//!
//! Router for the workspace provider, DTO and query children; each child owns
//! its contract.

/// Effect constructor for reading the workspace configuration path.
#[path = "ConfigurationPath.rs"]
pub mod ConfigurationPath;

/// Typed workspace folder, file-operation and text-diff DTOs.
#[path = "DTO.rs"]
pub mod DTO;

/// Effect constructor for finding files in the workspace.
#[path = "FindFiles.rs"]
pub mod FindFiles;

/// Effect constructor for the folder containing a URI.
#[path = "FolderInfo.rs"]
pub mod FolderInfo;

/// Effect constructor for every open workspace folder.
#[path = "FoldersInfo.rs"]
pub mod FoldersInfo;

/// Effect constructor for the workspace name.
#[path = "Name.rs"]
pub mod Name;

/// Effect constructor for opening a file in an editor.
#[path = "OpenFile.rs"]
pub mod OpenFile;

/// Trait for querying and managing the workspace.
#[path = "Provider.rs"]
pub mod Provider;
