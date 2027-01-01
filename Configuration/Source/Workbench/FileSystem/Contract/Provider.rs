//! # FileSystem::Provider: the file-system-provider contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares the
//!   `workspace.fs` / `registerFileSystemProvider` surface:
//!   `RegisterFileSystemProvider`, `UnregisterFileSystemProvider`, `ReadFile`,
//!   `WriteFile`, `Stat`, `ReadDirectory`, `CreateDirectory`, `Delete`,
//!   `Rename` and `Copy`.
//! - `MUST` address a provider resource by its `URL`, never by a local
//!   `PathBuf`: a provider may serve a non-`file` scheme (mechanism: `URL`
//!   parameter type).
//! - `MUST` return `DTO::Stat::DTOStat` metadata and the raw bytes for a read
//!   (mechanism: return types).
//! - Refuses a failed provider operation with `Common::Enum` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not own the provider's backing store or validate its scheme: the
//!   registered provider owns both.
//! - Does not model provider events
//!   (`onDidChangeFileSystemProviderRegistrations`,
//!   `onDidChangeFileSystemProviderCapabilities`); those cross the Sky event
//!   channel.
//! - Does not replace `Reader`/`Writer`/`Watcher`: those are the host-local
//!   filesystem contracts; this is the extension-contributed provider contract.

/// The file-system-provider contract for an environment component: scheme
/// registration and provider resource operations.
#[async_trait]
pub trait ContractProviderTrait:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Registers a file-system provider for `Scheme`.
	async fn RegisterFileSystemProvider(
		&self,

		Scheme: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,

		Options: Option<Value>,
	) -> Result<(), Common::ErrorCommon>;

	/// Removes the file-system provider registered for `Scheme`.
	async fn UnregisterFileSystemProvider(
		&self,

		Scheme: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Reads the resource at `URI` and returns its raw bytes.
	async fn ReadFile(&self, URI: Url) -> Result<Vec<u8>, Common::ErrorCommon>;

	/// Writes `Content` to the resource at `URI`.
	async fn WriteFile(
		&self,

		URI: Url,

		Content: Vec<u8>,

		Options: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Returns metadata for the resource at `URI`.
	async fn Stat(
		&self,

		URI: Url,
	) -> Result<Stat::DTOStat, Common::ErrorCommon>;

	/// Lists the entries of the directory at `URI` as `(Name, FileTypeBits)`.
	async fn ReadDirectory(
		&self,

		URI: Url,
	) -> Result<Vec<(String, u8)>, Common::ErrorCommon>;

	/// Creates the directory at `URI`.
	async fn CreateDirectory(
		&self,

		URI: Url,
	) -> Result<(), Common::ErrorCommon>;

	/// Deletes the resource at `URI`.
	async fn Delete(
		&self,

		URI: Url,

		Options: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Renames `Source` to `Target`.
	async fn Rename(
		&self,

		Source: Url,

		Target: Url,

		Options: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Copies `Source` to `Target`.
	async fn Copy(
		&self,

		Source: Url,

		Target: Url,

		Options: Value,
	) -> Result<(), Common::ErrorCommon>;
}

use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::{Environment, Error::Common, FileSystem::DTO::Stat};
