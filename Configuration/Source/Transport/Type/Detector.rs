//! # Transport::Type::Detector: runtime transport detection
//!
//! ## What this is
//!
//! The trait a backend implements to detect the best available transport for
//! the current environment, check one transport's availability, and list all
//! available transports.
//!
//! ## What it refuses
//!
//! - Nothing at this level: the trait's three methods are infallible; an
//!   implementation reports absence through `IsTransportAvailable` /
//!   `ListAvailableTransports` rather than an error.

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
