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

/// Transport type detector.
pub trait TypeDetector: Send + Sync {
	/// Detects the best available transport for the current environment.
	fn DetectBestTransport(&self) -> TransportMessageEnum;

	/// Checks if a specific transport is available in the current environment.
	fn IsTransportAvailable(&self, TransportKind: TransportMessageEnum)
	-> bool;

	/// Lists all available transports in the current environment.
	fn ListAvailableTransports(&self) -> Vec<TransportMessageEnum>;
}

use super::TransportMessageEnum;
