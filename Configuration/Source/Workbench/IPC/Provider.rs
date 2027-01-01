//! # IPC::Provider: the sidecar-communication contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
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
//! - `SendRequestToSideCarCancellable` adds a caller-held cancellation signal;
//!   the default ignores it and forwards to `SendRequestToSideCar`.
//! - `SendNotificationBatchToSideCar` sends an ordered batch of `(Method,
//!   Parameters)` notifications; the default sends them one by one.
//! - `SendRequestToSideCarWithPriority` adds a priority hint (lower number is
//!   higher priority); the default ignores it.
//! - `SendRequestToSideCarDeduplicated` adds an explicit deduplication key so
//!   identical in-flight requests can share one reply; the default ignores it.
//!
//! ## Limits
//!
//! - Does not implement the transport (gRPC today) or enforce
//!   `TimeoutMilliseconds`; implementations own them.
//! - The default cancellation, batching, priority and deduplication methods
//!   provide no extra behaviour; an implementation that does not override them
//!   keeps the plain request/notification semantics.

/// An abstract service contract for an environment component that can
/// communicate with external sidecar processes (like `Cocoon`).
///
/// Implemented by `MountainEnvironment` and typically uses gRPC as the
/// underlying transport mechanism to send and receive messages.
#[async_trait]
pub trait IPCProviderTrait:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Sends a notification (a fire-and-forget message) to a specified
	/// sidecar. Does not wait for a response.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the send.
	async fn SendNotificationToSideCar(
		&self,

		SideCarIdentifier: String,

		Method: String,

		Parameters: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Sends a request to a specified sidecar and awaits a response.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the host refuses the call or the response
	/// times out.
	async fn SendRequestToSideCar(
		&self,

		SideCarIdentifier: String,

		Method: String,

		Parameters: Value,

		TimeoutMilliseconds: u64,
	) -> Result<Value, Common::ErrorCommon>;

	/// Sends a request that can be cancelled through `CancelSignal`.
	///
	/// The default ignores the signal and forwards to
	/// `SendRequestToSideCar`.
	async fn SendRequestToSideCarCancellable(
		&self,

		SideCarIdentifier: String,

		Method: String,

		Parameters: Value,

		TimeoutMilliseconds: u64,

		CancelSignal: watch::Receiver<bool>,
	) -> Result<Value, Common::ErrorCommon> {
		let _ = CancelSignal;

		self.SendRequestToSideCar(
			SideCarIdentifier,
			Method,
			Parameters,
			TimeoutMilliseconds,
		)
		.await
	}

	/// Sends an ordered batch of notifications to one sidecar.
	///
	/// The default sends each notification through
	/// `SendNotificationToSideCar` in order.
	async fn SendNotificationBatchToSideCar(
		&self,

		SideCarIdentifier: String,

		Notifications: Vec<(String, Value)>,
	) -> Result<(), Common::ErrorCommon> {
		for (Method, Parameters) in Notifications {
			self.SendNotificationToSideCar(
				SideCarIdentifier.clone(),
				Method,
				Parameters,
			)
			.await?;
		}

		Ok(())
	}

	/// Sends a request with a priority hint: lower numbers are served first.
	///
	/// The default ignores `Priority` and forwards to
	/// `SendRequestToSideCar`.
	async fn SendRequestToSideCarWithPriority(
		&self,

		SideCarIdentifier: String,

		Method: String,

		Parameters: Value,

		TimeoutMilliseconds: u64,

		Priority: u8,
	) -> Result<Value, Common::ErrorCommon> {
		let _ = Priority;

		self.SendRequestToSideCar(
			SideCarIdentifier,
			Method,
			Parameters,
			TimeoutMilliseconds,
		)
		.await
	}

	/// Sends a request that shares one in-flight execution with every other
	/// request carrying the same `(sidecar, method, DeduplicationKey)`.
	///
	/// The default ignores `DeduplicationKey` and forwards to
	/// `SendRequestToSideCar`.
	async fn SendRequestToSideCarDeduplicated(
		&self,

		SideCarIdentifier: String,

		Method: String,

		Parameters: Value,

		TimeoutMilliseconds: u64,

		DeduplicationKey: String,
	) -> Result<Value, Common::ErrorCommon> {
		let _ = DeduplicationKey;

		self.SendRequestToSideCar(
			SideCarIdentifier,
			Method,
			Parameters,
			TimeoutMilliseconds,
		)
		.await
	}
}

use async_trait::async_trait;
use serde_json::Value;
use tokio::sync::watch;

use crate::{Environment, Error::Common};
