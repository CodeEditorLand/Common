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
//! - `UpdateStorageValueWithExpiry`, `SetStorageExpiry` and `GetStorageExpiry`
//!   add optional per-key TTL metadata; the default
//!   `UpdateStorageValueWithExpiry` forwards to `UpdateStorageValue` and the
//!   default expiry accessors report `NotImplemented` / no expiry.
//! - `SetStorageBinary` / `GetStorageBinary` read and write raw bytes; the
//!   default implementations refuse with `NotImplemented`.
//! - `ApplyStorageTransaction` applies a batch of `(key, Option<value>)`
//!   operations atomically: either every operation takes effect or none does.
//!   The default refuses with `NotImplemented`.
//! - `RegisterStorageKeysToSync`, `GetStorageSyncPayload` and
//!   `ApplyStorageSyncPayload` model the extension-declared sync key set and
//!   the sync payload exchange; the defaults refuse with `NotImplemented`.
//!
//! ## Limits
//!
//! - Does not guarantee atomicity across keys or scopes; only `SetAllStorage`
//!   replaces a whole scope.
//! - Key names are opaque strings: no enumeration beyond `GetAllStorage` and no
//!   key validation.
//! - Does not define the on-disk format; the host owns the file layout.
//! - Does not deliver event payloads itself: `OnDidChangeStorage` records a
//!   listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band through the Sky event channel.
//! - The default TTL, binary, transaction and sync methods do not implement
//!   anything: a provider that does not override them reports the honest
//!   refusal, and `GetStorageExpiry` reports "no expiry".

/// An abstract service contract for an environment component that provides
/// persistent key-value storage, similar to VS Code's Memento API.
///
/// Implemented by `MountainEnvironment` and responsible for reading from and
/// writing to the appropriate JSON storage files on disk, separating global
/// state from workspace-specific state.
#[async_trait]
pub trait StorageProviderTrait:
	Environment::RuntimeEnvironment + Send + Sync {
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

		IsGlobalScope: bool,

		Key: &str,
	) -> Result<Option<Value>, Common::ErrorCommon>;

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

		IsGlobalScope: bool,

		Key: String,

		ValueToSet: Option<Value>,
	) -> Result<(), Common::ErrorCommon>;

	/// Retrieves the entire storage state for a given scope.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot read the store.
	async fn GetAllStorage(
		&self,

		IsGlobalScope: bool,
	) -> Result<Value, Common::ErrorCommon>;

	/// Overwrites the entire storage state for a given scope with a new state.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the host cannot replace the store.
	async fn SetAllStorage(
		&self,

		IsGlobalScope: bool,

		FullState: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Returns every key stored in one scope.
	async fn GetStorageKeys(
		&self,

		IsGlobalScope: bool,
	) -> Result<Vec<String>, Common::ErrorCommon> {
		let _ = IsGlobalScope;

		Ok(Vec::new())
	}

	/// Returns every key/value pair stored in one scope.
	async fn GetStorageEntries(
		&self,

		IsGlobalScope: bool,
	) -> Result<Vec<DTO::StorageEntry::DTOStorageEntry>, Common::ErrorCommon>
	{
		let _ = IsGlobalScope;

		Ok(Vec::new())
	}

	/// Subscribes to storage changes for `ListenerHandle`.
	async fn OnDidChangeStorage(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Storage::OnDidChangeStorage".to_string(),
		})
	}

	/// Stores a value with an optional absolute expiry timestamp.
	///
	/// The default forwards to `UpdateStorageValue` and ignores the expiry.
	async fn UpdateStorageValueWithExpiry(
		&self,

		IsGlobalScope: bool,

		Key: String,

		ValueToSet: Option<Value>,

		ExpiresAtUnixMilliseconds: Option<u64>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ExpiresAtUnixMilliseconds;

		self.UpdateStorageValue(IsGlobalScope, Key, ValueToSet).await
	}

	/// Changes the expiry timestamp of an existing key without rewriting its
	/// value. `None` removes the expiry.
	async fn SetStorageExpiry(
		&self,

		IsGlobalScope: bool,

		Key: String,

		ExpiresAtUnixMilliseconds: Option<u64>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (IsGlobalScope, Key, ExpiresAtUnixMilliseconds);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Storage::SetStorageExpiry".to_string(),
		})
	}

	/// Returns the absolute expiry timestamp for a key, or `None` when the key
	/// has no expiry.
	async fn GetStorageExpiry(
		&self,

		IsGlobalScope: bool,

		Key: &str,
	) -> Result<Option<u64>, Common::ErrorCommon> {
		let _ = (IsGlobalScope, Key);

		Ok(None)
	}

	/// Stores raw binary bytes under a key.
	async fn SetStorageBinary(
		&self,

		IsGlobalScope: bool,

		Key: String,

		Bytes: Vec<u8>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (IsGlobalScope, Key, Bytes);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Storage::SetStorageBinary".to_string(),
		})
	}

	/// Reads raw binary bytes stored under a key.
	async fn GetStorageBinary(
		&self,

		IsGlobalScope: bool,

		Key: &str,
	) -> Result<Option<Vec<u8>>, Common::ErrorCommon> {
		let _ = (IsGlobalScope, Key);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Storage::GetStorageBinary".to_string(),
		})
	}

	/// Applies `Operations` as one atomic batch. Each operation is a
	/// `(key, Option<value>)` pair: `Some` sets the key and `None` deletes it.
	/// A failure in any operation leaves the whole scope unchanged.
	async fn ApplyStorageTransaction(
		&self,

		IsGlobalScope: bool,

		Operations: Vec<(String, Option<Value>)>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (IsGlobalScope, Operations);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Storage::ApplyStorageTransaction".to_string(),
		})
	}

	/// Records the keys an extension wants included in Settings Sync.
	async fn RegisterStorageKeysToSync(
		&self,

		IsGlobalScope: bool,

		ExtensionID: String,

		Keys: Vec<String>,
	) -> Result<(), Common::ErrorCommon> {
		let _ = (IsGlobalScope, ExtensionID, Keys);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Storage::RegisterStorageKeysToSync".to_string(),
		})
	}

	/// Exports the values of every registered sync key in one scope as a sync
	/// payload object (`{ schemaVersion, entries, updatedAt }`).
	async fn GetStorageSyncPayload(
		&self,

		IsGlobalScope: bool,
	) -> Result<Value, Common::ErrorCommon> {
		let _ = IsGlobalScope;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Storage::GetStorageSyncPayload".to_string(),
		})
	}

	/// Merges a sync payload into one scope and returns the number of keys
	/// applied.
	async fn ApplyStorageSyncPayload(
		&self,

		IsGlobalScope: bool,

		Payload: Value,
	) -> Result<usize, Common::ErrorCommon> {
		let _ = (IsGlobalScope, Payload);

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Storage::ApplyStorageSyncPayload".to_string(),
		})
	}
}

use async_trait::async_trait;
use serde_json::Value;

use super::DTO;
use crate::{Environment, Error::Common};
