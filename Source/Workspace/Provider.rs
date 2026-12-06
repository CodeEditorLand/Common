//! # Workspace::Provider: the workspace contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can provide
//! information about the current workspace: folders, name, configuration path,
//! trust, file search and opening a file.
//!
//! ## Why it exists
//!
//! The workspace is the unit a caller reasons about, but its folders, trust
//! state and configuration live in the host. One contract answers every
//! question about it, so no caller re-derives the layout.
//!
//! ## What it refuses
//!
//! - A guessed folder: the containing folder is looked up by URI, not by path
//!   prefix.
//! - A silent trust decision: the prompt is a host operation and returns its
//!   answer.
//!
//! Exports: `Trait`.

use std::path::PathBuf;

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can provide
/// information about the current workspace.
///
/// Primary interface for interacting with workspace folders, configuration
/// paths, trust settings, and for performing workspace-wide operations like
/// finding files.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Retrieves information about all currently open workspace folders.
	///
	/// # Returns
	/// A `Result` containing a vector of tuples, where each tuple is
	/// `(FolderURI, FolderName, FolderIndex)`.
	async fn GetWorkspaceFoldersInfo(
		&self,
	) -> Result<Vec<(Url, String, usize)>, Common::Enum>;

	/// Retrieves information for the specific workspace folder that contains
	/// the given URI.
	///
	/// # Parameters
	/// * `URIToMatch`: The URI to find the containing folder for.
	async fn GetWorkspaceFolderInfo(
		&self,

		URIToMatch:Url,
	) -> Result<Option<(Url, String, usize)>, Common::Enum>;

	/// Gets the name of the current workspace.
	async fn GetWorkspaceName(&self) -> Result<Option<String>, Common::Enum>;

	/// Gets the path to the workspace configuration file (e.g., a
	/// `.code-workspace` file), if one exists.
	async fn GetWorkspaceConfigurationPath(
		&self,
	) -> Result<Option<PathBuf>, Common::Enum>;

	/// Checks if the current workspace is trusted by the user.
	async fn IsWorkspaceTrusted(&self) -> Result<bool, Common::Enum>;

	/// Prompts the user to grant or deny trust to the current workspace.
	///
	/// # Parameters
	/// * `Options`: Optional DTO with further information for the trust prompt.
	async fn RequestWorkspaceTrust(
		&self,

		Options:Option<Value>,
	) -> Result<bool, Common::Enum>;

	/// Finds files within the workspace matching the given criteria.
	///
	/// # Parameters
	/// * `IncludePatternDTO`: A DTO representing the glob pattern to include.
	/// * `ExcludePatternDTO`: An optional DTO for files/folders to exclude.
	/// * `MaxResults`: An optional limit on the number of results to return.
	/// * `UseIgnoreFiles`: Whether to respect `.gitignore`-style ignore files.
	/// * `FollowSymlinks`: Whether to follow symbolic links during the search.
	async fn FindFilesInWorkspace(
		&self,

		IncludePatternDTO:Value,

		ExcludePatternDTO:Option<Value>,

		MaxResults:Option<usize>,

		UseIgnoreFiles:bool,

		FollowSymlinks:bool,
	) -> Result<Vec<Url>, Common::Enum>;

	/// Requests that the host application open the specified file path in an
	/// editor.
	async fn OpenFile(&self, Path:PathBuf) -> Result<(), Common::Enum>;
}
