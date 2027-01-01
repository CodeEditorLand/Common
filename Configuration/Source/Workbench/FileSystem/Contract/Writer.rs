//! # FileSystem::Writer: the write filesystem contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
//!   `WriteFile`, `CreateDirectory`, `Delete`, `Rename`, `Copy` and
//!   `CreateFile`, each returning `Result<(), Common::Enum>`.
//! - `MUST NOT` name a concrete host: the contract depends only on
//!   `Environment::RuntimeEnvironment` (mechanism: trait bound).
//! - Refuses a failed operation with `Common::Enum` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not implement the operations, resolve paths or decide how
//!   `Recursive`, `Overwrite`, `Create` and `UseTrash` are honoured;
//!   implementations own them.

/// An abstract service contract for an environment component that can perform
/// write and modification filesystem operations.
///
/// Implemented by `MountainEnvironment` and typically uses `tokio::fs` to
/// fulfill the contract. Separating write operations from read operations
/// allows capabilities to be granted on a need-to-know basis.
#[async_trait]
pub trait ContractWriter:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Writes byte content to a file.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the write.
	async fn WriteFile(
		&self,

		Path: &PathBuf,

		Content: Vec<u8>,

		Create: bool,

		Overwrite: bool,
	) -> Result<(), Common::ErrorCommon>;

	/// Creates a directory at the specified path.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the creation.
	async fn CreateDirectory(
		&self,

		Path: &PathBuf,

		Recursive: bool,
	) -> Result<(), Common::ErrorCommon>;

	/// Deletes a file or directory.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the deletion.
	async fn Delete(
		&self,

		Path: &PathBuf,

		Recursive: bool,

		UseTrash: bool,
	) -> Result<(), Common::ErrorCommon>;

	/// Renames (moves) a file or directory.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the rename.
	async fn Rename(
		&self,

		Source: &PathBuf,

		Target: &PathBuf,

		Overwrite: bool,
	) -> Result<(), Common::ErrorCommon>;

	/// Copies a file or directory.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the copy.
	async fn Copy(
		&self,

		Source: &PathBuf,

		Target: &PathBuf,

		Overwrite: bool,
	) -> Result<(), Common::ErrorCommon>;

	/// Creates a new, empty file at the specified path. This is a convenience
	/// method that will fail if the file already exists.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the creation or the file
	/// already exists.
	async fn CreateFile(
		&self,

		Path: &PathBuf,
	) -> Result<(), Common::ErrorCommon>;
}

use std::path::PathBuf;

use async_trait::async_trait;

use crate::{Environment, Error::Common};
