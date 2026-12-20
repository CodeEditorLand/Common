//! # Workspace::Provider: the workspace contract
//!
//! ## Contract
//!
//! - `GetWorkSpaceFoldersInfo() -> Result<Vec<(Url, String, usize)>,
//!   Common::Enum>`: every open folder as `(FolderURI, FolderName,
//!   FolderIndex)`.
//! - `GetWorkSpaceFolderInfo(URIToMatch) -> Result<Option<(Url, String,
//!   usize)>, Common::Enum>`: the open folder containing `URIToMatch`, or
//!   `None`; the argument is a `Url`, not a path (mechanism: type).
//! - `GetWorkSpaceName() -> Result<Option<String>, Common::Enum>`: the current
//!   workspace's display name, or `None`.
//! - `GetWorkSpaceConfigurationPath() -> Result<Option<PathBuf>,
//!   Common::Enum>`: the workspace configuration file's path (for example a
//!   `.code-workspace` file), or `None`.
//! - `IsWorkSpaceTrusted() -> Result<bool, Common::Enum>`: whether the user
//!   trusts the current workspace.
//! - `RequestWorkSpaceTrust(Options) -> Result<bool, Common::Enum>`: prompts
//!   the user and returns their answer.
//! - `FindFilesInWorkSpace(IncludePatternDTO, ExcludePatternDTO, MaxResults,
//!   UseIgnoreFiles, FollowSymlinks) -> Result<Vec<Url>, Common::Enum>`: the
//!   files matching the include and exclude globs.
//! - `OpenFile(Path) -> Result<(), Common::Enum>`: asks the host to open a file
//!   path in an editor.
//! - `MUST` answer every operation as `Result<_, Common::Enum>`: `Ok(None)` is
//!   an absent value, not a failure (mechanism: `Result<Option<_>, ...>`).
//!
//! ## Limits
//!
//! - Does not read or watch the filesystem: the host owns the folder layout and
//!   the search.
//! - Does not model `Options` or the glob patterns: they are opaque `Value`s.
//! - Does not guarantee a trust decision is persisted: `RequestWorkSpaceTrust`
//!   returns the answer of one prompt.
//!
//! Because: folders, trust state and configuration live in the host, so one
//! contract answers every question and no caller re-derives the layout.

use std::path::PathBuf;

use async_trait::async_trait;

use serde_json::Value;

use url::Url;

use crate::{Environment, Error::Common};

/// The workspace contract for an environment component: folders, name,
/// configuration path, trust, file search and opening a file.
///
/// The primary interface for interacting with workspace folders, configuration
/// paths, trust settings, and for performing workspace-wide operations like
/// finding files.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {

	/// Retrieves information about all currently open workspace folders.
	///
	/// # Returns
	/// A `Result` containing a vector of tuples, where each tuple is
	/// `(FolderURI, FolderName, FolderIndex)`.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot read the folder list.
	async fn GetWorkSpaceFoldersInfo(
		&self,
	) -> Result<Vec<(Url, String, usize)>, Common::Enum>;

	/// Retrieves information for the specific workspace folder that contains
	/// the given URI.
	///
	/// # Parameters
	/// * `URIToMatch`: The URI to find the containing folder for.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot resolve the folder.
	async fn GetWorkSpaceFolderInfo(
		&self,

		URIToMatch:Url,
	) -> Result<Option<(Url, String, usize)>, Common::Enum>;

	/// Gets the name of the current workspace.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot read the name.
	async fn GetWorkSpaceName(&self) -> Result<Option<String>, Common::Enum>;

	/// Gets the path to the workspace configuration file (e.g., a
	/// `.code-workspace` file), if one exists.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot read the path.
	async fn GetWorkSpaceConfigurationPath(
		&self,
	) -> Result<Option<PathBuf>, Common::Enum>;

	/// Checks if the current workspace is trusted by the user.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot read the trust state.
	async fn IsWorkSpaceTrusted(&self) -> Result<bool, Common::Enum>;

	/// Prompts the user to grant or deny trust to the current workspace.
	///
	/// # Parameters
	/// * `Options`: Optional DTO with further information for the trust prompt.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot show the prompt.
	async fn RequestWorkSpaceTrust(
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
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot run the search.
	async fn FindFilesInWorkSpace(
		&self,

		IncludePatternDTO:Value,

		ExcludePatternDTO:Option<Value>,

		MaxResults:Option<usize>,

		UseIgnoreFiles:bool,

		FollowSymlinks:bool,
	) -> Result<Vec<Url>, Common::Enum>;

	/// Requests that the host application open the specified file path in an
	/// editor.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot open the file.
	async fn OpenFile(&self, Path:PathBuf) -> Result<(), Common::Enum>;
}
