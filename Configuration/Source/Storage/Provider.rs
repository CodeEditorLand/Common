//! # Storage::Provider: the Memento storage contract
//!
//! ## Contract
//!
//! - `GetStorageValue(IsGlobalScope, Key) -> Result<Option<Value>,
//!   Common::Enum>`: reads one key; `Ok(None)` when the key is absent.
//! - `UpdateStorageValue(IsGlobalScope, Key, ValueToSet) -> Result<(),
//!   Common::Enum>`: writes one key; `None` deletes it (mechanism:
//!   `Option<Value>`).
//! - `GetAllStorage(IsGlobalScope) -> Result<Value, Common::Enum>`: returns the
//!   whole state of one scope.
//! - `SetAllStorage(IsGlobalScope, FullState) -> Result<(), Common::Enum>`:
//!   replaces the whole state of one scope.
//! - `MUST NOT` expose a file path or storage layout: a caller names only a
//!   scope flag and a key (mechanism: `bool` and `&str`/`String` arguments).
//! - `GetStorageKeys`, `GetStorageEntries` and `OnDidChangeStorage` are
//!   provided methods with honest empty/`NotImplemented` defaults.
//!
//! ## Limits
//!
//! - Does not guarantee atomicity across keys or scopes; only `SetAllStorage`
//!   replaces a whole scope.
//! - Key names are opaque strings: no enumeration beyond `GetAllStorage` and no
//!   key validation.
//! - Does not define the on-disk format; the host owns the file layout.

use async_trait::async_trait;
use serde_json::Value;

use super::DTO;
use crate::{Environment, Error::Common};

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
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot read the store.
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
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot write the store.
	async fn UpdateStorageValue(
		&self,

		IsGlobalScope:bool,

		Key:String,

		ValueToSet:Option<Value>,
	) -> Result<(), Common::Enum>;

	/// Retrieves the entire storage state for a given scope.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot read the store.
	async fn GetAllStorage(
		&self,

		IsGlobalScope:bool,
	) -> Result<Value, Common::Enum>;

	/// Overwrites the entire storage state for a given scope with a new state.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot replace the store.
	async fn SetAllStorage(
		&self,

		IsGlobalScope:bool,

		FullState:Value,
	) -> Result<(), Common::Enum>;

	/// Returns every key stored in one scope.
	async fn GetStorageKeys(
		&self,

		IsGlobalScope:bool,
	) -> Result<Vec<String>, Common::Enum> {
		let _ = IsGlobalScope;

		Ok(Vec::new())
	}

	/// Returns every key/value pair stored in one scope.
	async fn GetStorageEntries(
		&self,

		IsGlobalScope:bool,
	) -> Result<Vec<DTO::StorageEntry>, Common::Enum> {
		let _ = IsGlobalScope;

		Ok(Vec::new())
	}

	/// Subscribes to storage changes for `ListenerHandle`.
	async fn OnDidChangeStorage(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Common::Enum> {
		let _ = ListenerHandle;

		Err(Common::Enum::NotImplemented {
			FeatureName:"Storage::OnDidChangeStorage".to_string(),
		})
	}
}
