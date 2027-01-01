//! # Secret::Provider: the keychain contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync`: one capability for
//!   the secure storage and retrieval of sensitive values through an OS
//!   keychain or credential store.
//! - `GetSecret(ExtensionIdentifier, Key) -> Result<Option<String>,
//!   Common::Enum>`: returns `Ok(Some(Value))` when found and `Ok(None)` when
//!   absent.
//! - `StoreSecret(ExtensionIdentifier, Key, Value) -> Result<(), Common::Enum>`
//!   and `DeleteSecret(ExtensionIdentifier, Key) -> Result<(), Common::Enum>`:
//!   write and remove one namespaced secret.
//! - `MUST` namespace every secret by `ExtensionIdentifier`: each operation
//!   takes the namespace beside the key (mechanism: type).
//! - `GetSecretKeys` and `OnDidChangeSecret` are provided methods with honest
//!   empty/`NotImplemented` defaults.
//! - Refuses a failed keychain operation: the host's `Common::Enum` is
//!   propagated (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not enforce encryption or pick a backend: the implementation chooses
//!   the credential store and owns its guarantees.
//! - Does not deliver event payloads itself: `OnDidChangeSecret` records a
//!   listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band.
//!
//! Because: a secret is namespaced by the extension that owns it, so one
//! extension can never read another's.

/// An abstract service contract for an environment component that handles the
/// secure storage and retrieval of sensitive information like API tokens.
///
/// Implemented by `MountainEnvironment` and typically uses a library like
/// `keyring` to interact with the native operating system's credential
/// manager. Secrets are namespaced by an `ExtensionIdentifier` to ensure that
/// one extension cannot access the secrets of another.
#[async_trait]
pub trait SecretProviderTrait:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Retrieves a secret for a given extension and key.
	///
	/// # Parameters
	/// * `ExtensionIdentifier`: The ID of the extension that owns the secret.
	/// * `Key`: The key identifying the secret.
	///
	/// # Returns
	/// A `Result` containing an `Option<String>`. It resolves to
	/// `Ok(Some(Value))` if the secret is found, `Ok(None)` if not found, or
	/// an `Err` on failure.
	async fn GetSecret(
		&self,

		ExtensionIdentifier: String,

		Key: String,
	) -> Result<Option<String>, Common::ErrorCommon>;

	/// Stores a secret for a given extension and key.
	///
	/// # Parameters
	/// * `ExtensionIdentifier`: The ID of the extension that owns the secret.
	/// * `Key`: The key to store the secret under.
	/// * `Value`: The secret value to be stored.
	async fn StoreSecret(
		&self,

		ExtensionIdentifier: String,

		Key: String,

		Value: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Deletes a secret for a given extension and key.
	///
	/// # Parameters
	/// * `ExtensionIdentifier`: The ID of the extension that owns the secret.
	/// * `Key`: The key of the secret to delete.
	async fn DeleteSecret(
		&self,

		ExtensionIdentifier: String,

		Key: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Returns the keys stored for `ExtensionIdentifier`.
	async fn GetSecretKeys(
		&self,

		ExtensionIdentifier: String,
	) -> Result<Vec<String>, Common::ErrorCommon> {
		let _ = ExtensionIdentifier;

		Ok(Vec::new())
	}

	/// Subscribes to secret changes for `ListenerHandle`.
	async fn OnDidChangeSecret(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Secret::OnDidChangeSecret".to_string(),
		})
	}
}

use async_trait::async_trait;

use crate::{Environment, Error::Common};
