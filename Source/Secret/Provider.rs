//! # Secret::Provider: the keychain contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that handles the
//! secure storage and retrieval of sensitive information such as API tokens,
//! abstracting an OS-level keychain or credential store.
//!
//! ## Why it exists
//!
//! A secret is namespaced by the extension that owns it, so one extension can
//! never read another's. One contract carries that namespace and the three
//! operations, and the host keeps the keychain detail.
//!
//! ## What it refuses
//!
//! - A plaintext store: the contract names secure storage, not a file.
//! - A shared namespace: every call carries `ExtensionIdentifier`.
//!
//! Exports: `Trait`.

use async_trait::async_trait;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that handles the
/// secure storage and retrieval of sensitive information like API tokens.
///
/// Implemented by `MountainEnvironment` and typically uses a library like
/// `keyring` to interact with the native operating system's credential
/// manager. Secrets are namespaced by an `ExtensionIdentifier` to ensure that
/// one extension cannot access the secrets of another.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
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

		ExtensionIdentifier:String,

		Key:String,
	) -> Result<Option<String>, Common::Enum>;

	/// Stores a secret for a given extension and key.
	///
	/// # Parameters
	/// * `ExtensionIdentifier`: The ID of the extension that owns the secret.
	/// * `Key`: The key to store the secret under.
	/// * `Value`: The secret value to be stored.
	async fn StoreSecret(
		&self,

		ExtensionIdentifier:String,

		Key:String,

		Value:String,
	) -> Result<(), Common::Enum>;

	/// Deletes a secret for a given extension and key.
	///
	/// # Parameters
	/// * `ExtensionIdentifier`: The ID of the extension that owns the secret.
	/// * `Key`: The key of the secret to delete.
	async fn DeleteSecret(
		&self,

		ExtensionIdentifier:String,

		Key:String,
	) -> Result<(), Common::Enum>;
}
