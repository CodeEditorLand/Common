//! # Storage::Provider: the Memento storage contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that provides
//! persistent key-value storage, similar to VS Code's Memento API.
//!
//! ## Why it exists
//!
//! Extension state outlives the process and is split between global and
//! workspace scope. One contract names both scopes and the batch operations,
//! so the host owns the file layout and no extension learns it.
//!
//! ## What it refuses
//!
//! - A concrete file: the contract names a scope and a key, not a path.
//! - A half-written state: `SetAllStorage` replaces a whole scope.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that provides
/// persistent key-value storage, similar to VS Code's Memento API.
///
/// Implemented by `MountainEnvironment` and responsible for reading from and
/// writing to the appropriate JSON storage files on disk, separating global
/// state from workspace-specific state.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Retrieves a value from storage for a given key and scope.
	///
	/// # Parameters
	/// * `IsGlobalScope`: If `true`, retrieves from global storage; otherwise,
	///   retrieves from the current workspace's storage.
	/// * `Key`: The key of the value to retrieve.
	///
	/// # Returns
	/// A `Result` containing an `Option<Value>`. It resolves to
	/// `Ok(Some(Value))` if the key exists, `Ok(None)` if it does not, or an
	/// `Err` on failure (e.g., I/O error).
	async fn GetStorageValue(
		&self,

		IsGlobalScope:bool,

		Key:&str,
	) -> Result<Option<Value>, Common::Enum>;

	/// Updates or stores a value in storage for a given key and scope.
	///
	/// # Parameters
	/// * `IsGlobalScope`: If `true`, updates global storage; otherwise,
	///   workspace storage.
	/// * `Key`: The key of the value to update.
	/// * `ValueToSet`: The `serde_json::Value` to store. If this is `None`, the
	///   key should be deleted from storage.
	async fn UpdateStorageValue(
		&self,

		IsGlobalScope:bool,

		Key:String,

		ValueToSet:Option<Value>,
	) -> Result<(), Common::Enum>;

	/// Retrieves the entire storage state for a given scope.
	async fn GetAllStorage(
		&self,

		IsGlobalScope:bool,
	) -> Result<Value, Common::Enum>;

	/// Overwrites the entire storage state for a given scope with a new state.
	async fn SetAllStorage(
		&self,

		IsGlobalScope:bool,

		FullState:Value,
	) -> Result<(), Common::Enum>;
}
