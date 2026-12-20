//! # Transport::Type::Detector: runtime transport detection
//!
//! ## Contract
//!
//! - `Trait: Send + Sync` requires `DetectBestTransport() -> Enum`,
//!   `IsTransportAvailable(Enum) -> bool` and `ListAvailableTransports() ->
//!   Vec<Enum>`.
//! - `MUST` report absence through `IsTransportAvailable` or
//!   `ListAvailableTransports` rather than an error: all three methods are
//!   infallible.
//!
//! ## Limits
//!
//! - The trait defines no probing mechanism or caching contract; an
//!   implementation decides how availability is determined.

use super::Enum;

/// Transport type detector.
pub trait Trait: Send + Sync {

	/// Detects the best available transport for the current environment.
	fn DetectBestTransport(&self) -> Enum;

	/// Checks if a specific transport is available in the current environment.
	fn IsTransportAvailable(&self, TransportKind:Enum) -> bool;

	/// Lists all available transports in the current environment.
	fn ListAvailableTransports(&self) -> Vec<Enum>;
}
