//! # FileSystem::Reader: the read filesystem contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
//!   `ReadFile(&self, Path: &PathBuf) -> Result<Vec<u8>, Common::Enum>`,
//!   `StatFile(&self, Path: &PathBuf) -> Result<Stat::DTOStat, Common::Enum>`
//!   and `ReadDirectory(&self, Path: &PathBuf) -> Result<Vec<(String,
//!   Type::ContractDTOEnum)>, Common::Enum>`.
//! - `MUST NOT` name a concrete host: the contract depends only on
//!   `Environment::RuntimeEnvironment` (mechanism: trait bound).
//! - Refuses a failed operation with `Common::Enum` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not implement the operations, resolve paths or decode file contents;
//!   implementations own them.

/// An abstract service contract for an environment component that can perform
/// read-only filesystem operations.
///
/// Implemented by `MountainEnvironment` and typically uses `tokio::fs` to
/// fulfill the contract. Separating read operations from write operations
/// allows read-only consumers to depend on read capability alone.
#[async_trait]
pub trait ContractReader:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Reads the entire content of a file into a byte vector.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the read.
	async fn ReadFile(
		&self,

		Path: &PathBuf,
	) -> Result<Vec<u8>, Common::ErrorCommon>;

	/// Reads metadata for a file or directory.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the `stat`.
	async fn StatFile(
		&self,

		Path: &PathBuf,
	) -> Result<Stat::DTOStat, Common::ErrorCommon>;

	/// Reads the entries of a directory.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the listing.
	async fn ReadDirectory(
		&self,

		Path: &PathBuf,
	) -> Result<Vec<(String, Type::ContractDTOEnum)>, Common::ErrorCommon>;
}

use std::path::PathBuf;

use async_trait::async_trait;

use crate::{
	Environment,
	Error::Common,
	FileSystem::DTO::{Stat, Type},
};
