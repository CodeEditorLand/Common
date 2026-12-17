//! # FileSystemReader Trait
//!
//! ## What this is
//!
//! The abstract read-only filesystem contract (`ReadFile`, `StatFile`,
//! `ReadDirectory`), implemented by `MountainEnvironment`; separated from
//! writes so read-only consumers do not need write capability.
//!
//! ## What it refuses
//!
//! - Every operation is fallible: each returns `Result<_, Common::Enum>` so an
//!   I/O failure surfaces its error.

use std::path::PathBuf;

use async_trait::async_trait;

use super::DTO::{Stat, Type};
use crate::{Environment, Error::Common};

/// An abstract service contract for an environment component that can perform
/// read-only filesystem operations.
/// Implemented by `MountainEnvironment` and typically uses `tokio::fs` to
/// fulfill the contract. Separating read operations from write operations
/// allows for more granular and secure dependency injection, as some parts of
/// the application may only need read access.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Reads the entire content of a file into a byte vector.
	///
	/// # Parameters
	/// * `Path`: The `PathBuf` of the file to read.
	///
	/// # Returns
	/// A `Result` containing the file's content as `Vec<u8>`.
	async fn ReadFile(&self, Path:&PathBuf) -> Result<Vec<u8>, Common::Enum>;

	/// Reads metadata for a file or directory.
	///
	/// # Parameters
	/// * `Path`: The `PathBuf` of the file or directory to stat.
	///
	/// # Returns
	/// A `Result` containing the `FileSystemStatDTO` metadata.
	async fn StatFile(
		&self,

		Path:&PathBuf,
	) -> Result<Stat::Struct, Common::Enum>;

	/// Reads the entries of a directory.
	///
	/// # Parameters
	/// * `Path`: The `PathBuf` of the directory to read.
	///
	/// # Returns
	/// A `Result` containing a vector of tuples, where each tuple is
	/// `(entry_name, entry_file_type)`.
	async fn ReadDirectory(
		&self,

		Path:&PathBuf,
	) -> Result<Vec<(String, Type::Enum)>, Common::Enum>;
}
