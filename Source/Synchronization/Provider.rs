//! # Synchronization::Provider: the user-data sync contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can
//! synchronize user data (settings, keybindings, extensions, snippets, etc.)
//! with a remote storage backend, such as a cloud service.
//!
//! ## Why it exists
//!
//! The editor treats sync as a capability, not a backend. One contract means a
//! cloud service, a self-hosted store and an offline queue are interchangeable.
//!
//! ## What it refuses
//!
//! - A named backend: the contract never mentions the service behind it.
//! - A partial push: the caller hands over the complete user data state.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use crate::{
	Environment,
	Error::Common,
};

/// An abstract service contract for an environment component that can
/// synchronize user data with a remote storage backend.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {
	/// Pushes the current local user data state to the remote sync service.
	///
	/// # Parameters
	/// * `UserData`: A `serde_json::Value` containing the complete user data to
	///   be synchronized.
	async fn PushUserData(&self, UserData:Value) -> Result<(), Common::Enum>;

	/// Pulls the latest user data state from the remote sync service.
	///
	/// # Returns
	/// A `Result` containing a `serde_json::Value` with the complete user
	/// data from the remote service, which can then be merged with and applied
	/// to the local configuration.
	async fn PullUserData(&self) -> Result<Value, Common::Enum>;
}
