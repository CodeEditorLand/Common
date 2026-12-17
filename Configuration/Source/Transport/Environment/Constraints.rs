//! # Transport::Environment::TransportConstraints: what a selection is constrained by
//!
//! ## What this is
//!
//! The constraints a transport selection must respect: allowed and forbidden
//! transport types (empty allowed list means all allowed), optional maximum
//! latency in milliseconds and optional maximum bandwidth in bytes per second.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct with defaults; the
//!   selection strategy owns enforcement.

use super::{super::Type, PerformanceLevel, ReliabilityLevel};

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
