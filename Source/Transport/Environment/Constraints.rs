//! # Transport::Environment::TransportConstraints: what a selection is constrained by
//!
//! Exports: `Struct`.

use super::PerformanceLevel;
use super::ReliabilityLevel;

#[derive(Debug, Clone)]
pub struct Struct {
	/// Allowed transport types (empty means all allowed)
	pub AllowedTransports:Vec<Type::Enum>,

	/// Forbidden transport types
	pub ForbiddenTransports:Vec<Type::Enum>,

	/// Maximum allowed latency in milliseconds
	pub MaximumLatencyMilliseconds:Option<u64>,

	/// Maximum allowed bandwidth in bytes per second
	pub MaximumBandwidthBytesPerSecond:Option<u64>,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			AllowedTransports:Vec::new(),

			ForbiddenTransports:Vec::new(),

			MaximumLatencyMilliseconds:None,

			MaximumBandwidthBytesPerSecond:None,
		}
	}
}

/// Central registry for managing transport strategies.
