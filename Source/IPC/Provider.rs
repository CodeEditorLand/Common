//! # IPC::Provider: the sidecar-communication contract
//!
//! ## What this is
//!
//! The abstract service contract for an environment component that can
//! communicate with external sidecar processes: one fire-and-forget
//! notification and one request-response call.
//!
//! ## Why it exists
//!
//! The host owns the transport (gRPC today); the extension host owns the
//! methods. One contract names both directions, so no caller learns the wire.
//!
//! ## What it refuses
//!
//! - A concrete transport: the contract names a sidecar and a method, not a
//!   channel.
//! - A renamed method: the method string is forwarded verbatim.
//!
//! Exports: `Trait`.

use async_trait::async_trait;
use serde_json::Value;

use crate::{Environment::Trait, Error::Common};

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
	/// # Parameters
	/// * `SideCarIdentifier`: The unique ID of the target sidecar process.
	/// * `Method`: The name of the notification method to be invoked on the
	///   sidecar.
	/// * `Parameters`: A `serde_json::Value` containing the parameters for the
	///   notification.
	async fn SendNotificationToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,
	) -> Result<(), Common::Enum>;

	/// Sends a request to a specified sidecar and awaits a response.
	///
	/// # Parameters
	/// * `SideCarIdentifier`: The unique ID of the target sidecar process.
	/// * `Method`: The name of the RPC method to be invoked on the sidecar.
	/// * `Parameters`: A `serde_json::Value` containing the parameters for the
	///   request.
	/// * `TimeoutMilliseconds`: The maximum time to wait for a response before
	///   failing.
	///
	/// # Returns
	/// A `Result` containing the `serde_json::Value` response from the
	/// sidecar.
	async fn SendRequestToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,
	) -> Result<Value, Common::Enum>;
}
