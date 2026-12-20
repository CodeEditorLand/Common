//! # IPC::Provider: the sidecar-communication contract
//!
//! ## Contract
//!
//! - `Trait: Environment::Trait + Send + Sync` declares
//!   `SendNotificationToSideCar(&self, SideCarIdentifier: String, Method:
//!   String, Parameters: Value) -> Result<(), Common::Enum>` and
//!   `SendRequestToSideCar(&self, SideCarIdentifier: String, Method: String,
//!   Parameters: Value, TimeoutMilliseconds: u64) -> Result<Value,
//!   Common::Enum>`.
//! - `MUST` forward `Method` verbatim; the contract does not rename it
//!   (mechanism: `Method: String` passed through).
//! - `MUST NOT` name a concrete transport: the contract names a sidecar and a
//!   method, not a channel (mechanism: trait bound).
//! - Refuses a failed call with `Common::Enum` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not implement the transport (gRPC today) or enforce
//!   `TimeoutMilliseconds`; implementations own them.

use async_trait::async_trait;

use serde_json::Value;

use crate::{Environment, Error::Common};

/// An abstract service contract for an environment component that can
/// communicate with external sidecar processes (like `Cocoon`).
///
/// Implemented by `MountainEnvironment` and typically uses gRPC as the
/// underlying transport mechanism to send and receive messages.
#[async_trait]
pub trait Trait: Environment::Trait + Send + Sync {

	/// Sends a notification (a fire-and-forget message) to a specified
	/// sidecar. Does not wait for a response.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the send.
	async fn SendNotificationToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,
	) -> Result<(), Common::Enum>;

	/// Sends a request to a specified sidecar and awaits a response.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the call or the response
	/// times out.
	async fn SendRequestToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,
	) -> Result<Value, Common::Enum>;
}
