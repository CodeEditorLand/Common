//! # Transport::Type::Detector: runtime transport detection
//!
//! Provides runtime detection of the appropriate transport based on the
//! environment and its capabilities.
//!
//! Exports: `Trait`.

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
