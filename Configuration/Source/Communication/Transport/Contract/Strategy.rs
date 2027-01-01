//! # Transport::Strategy: the transport contract
//!
//! ## Contract
//!
//! - `Trait: Send + Sync` requires `Connect`, `Disconnect`, `SendRequest`,
//!   `SendNotification`, `StreamEvents`, `IsConnected`, `LatencyMilliseconds`,
//!   `TransportKind`, `Configuration`, `SupportsStreaming`, `Capabilities` and
//!   `Metrics`.
//! - `MUST` return `Err(Error::Struct)` from every fallible operation rather
//!   than a fabricated empty result.
//! - Declares `Breaker`, `Capabilities`, `Code`, `Metrics` and `Test`.
//!
//! ## Limits
//!
//! - The trait enforces no state machine (connect before send) and no retry
//!   policy.
//! - `IsConnected` and `Metrics` are snapshots; `LatencyMilliseconds` is an
//!   estimate, not a measurement.

/// Core transport strategy trait.
///
/// Defines the essential operations that any transport mechanism must provide.
/// Components interact with transports through this trait, allowing them to be
/// transport-agnostic.
#[async_trait]
pub trait ContractStrategy: Send + Sync {
	/// Establishes a connection to the transport endpoint.
	async fn Connect(&mut self) -> Result<(), Error::MessageErrorRow>;

	/// Closes the connection and releases any associated resources.
	async fn Disconnect(&mut self) -> Result<(), Error::MessageErrorRow>;

	/// Sends a request and waits for a response.
	async fn SendRequest(
		&mut self,

		Request: Request::MessageRequestRow,
	) -> Result<Response::MessageResponseRow, Error::MessageErrorRow>;

	/// Sends a notification (fire-and-forget message).
	async fn SendNotification(
		&mut self,

		Notification: Request::MessageRequestRow,
	) -> Result<(), Error::MessageErrorRow>;

	/// Creates a stream of events from the transport.
	fn StreamEvents(
		&self,
	) -> std::result::Result<
		futures::stream::BoxStream<'static, Response::MessageResponseRow>,
		Error::MessageErrorRow,
	>;

	/// Checks if the transport is currently connected.
	fn IsConnected(&self) -> bool;

	/// Returns the estimated round-trip latency in milliseconds.
	fn LatencyMilliseconds(&self) -> u64;

	/// Returns the type of transport (gRPC, IPC, WASM, etc.).
	fn TransportKind(&self) -> TransportMessageEnum;

	/// Returns the transport's configuration.
	fn Configuration(&self) -> &Config::MessageConfiguration;

	/// Checks if the transport supports bidirectional streaming.
	fn SupportsStreaming(&self) -> bool;

	/// Returns the transport's current capabilities and limits.
	fn Capabilities(&self) -> Capabilities::StrategyCapabilities;

	/// Collects and returns current performance metrics.
	fn Metrics(&self) -> Metrics::StrategyMetricsRow;
}

/// The circuit-breaker state.
pub mod Breaker;

/// The capability set and its limits.
pub mod Capabilities;

/// The error-code taxonomy.
pub mod Code;

/// The performance metrics.
pub mod Metrics;

/// Error-code and metrics tests.
#[cfg(test)]
pub mod Test;

use async_trait::async_trait;

use crate::Transport::{
	Config,
	Error,
	Request,
	Response,
	Type::TransportMessageEnum,
};
