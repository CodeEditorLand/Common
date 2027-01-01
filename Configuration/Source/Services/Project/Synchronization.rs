//! # Synchronization: the user-data sync contract
//!
//! ## Contract
//!
//! - `PushUserData(UserData) -> Result<(), Common::Enum>`: sends the complete
//!   user data state to the remote sync service.
//! - `PullUserData() -> Result<Value, Common::Enum>`: returns the complete user
//!   data state held by the remote service.
//! - `MUST` transfer the whole state, not a delta (mechanism: one `Value`
//!   argument on push and one `Value` result on pull; no partial method).
//!
//! ## Limits
//!
//! - Does not name or select a backend: the contract never mentions the service
//!   behind it.
//! - Does not merge, validate or apply the pulled state: the caller merges it
//!   with the local configuration.
//! - Does not define conflict resolution or retry.

/// An abstract service contract for an environment component that can
/// synchronize user data with a remote storage backend.
#[async_trait]
pub trait ProjectSynchronization:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Pushes the current local user data state to the remote sync service.
	///
	/// # Parameters
	/// * `UserData`: A `serde_json::Value` containing the complete user data to
	///   be synchronized.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the push fails.
	async fn PushUserData(
		&self,

		UserData: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Pulls the latest user data state from the remote sync service.
	///
	/// # Returns
	/// A `Result` containing a `serde_json::Value` with the complete user
	/// data from the remote service, which can then be merged with and applied
	/// to the local configuration.
	///
	/// # Errors
	///
	/// Returns `Err(Common::Enum)` when the pull fails.
	async fn PullUserData(&self) -> Result<Value, Common::ErrorCommon>;
}

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment, Error::Common};
