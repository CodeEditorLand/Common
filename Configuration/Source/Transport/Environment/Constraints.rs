//! # Transport::Environment::Constraints: what a selection is constrained by
//!
//! ## Contract
//!
//! - `Struct` carries `AllowedTransports` (empty means all allowed),
//!   `ForbiddenTransports`, `MaximumLatencyMilliseconds` and
//!   `MaximumBandwidthBytesPerSecond`.
//! - `Default` leaves the lists empty and the limits `None`.
//!
//! ## Limits
//!
//! - Does not enforce the constraints; the selection strategy owns enforcement.

use super::{super::Type, PerformanceLevel, ReliabilityLevel};

/// Constraints a transport selection must respect.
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

			MaximumBandwidthBytesPerSecond:None,

			MaximumLatencyMilliseconds:None,
		}
	}
}
