//! # Transport::Environment::Constraints: what a selection is constrained by
//!
//! ## Contract
//!
//! - `EnvironmentConstraints` carries `AllowedTransports` (empty means all
//!   allowed), `ForbiddenTransports`, `MaximumLatencyMilliseconds` and
//!   `MaximumBandwidthBytesPerSecond`.
//! - `Default` leaves the lists empty and the limits `None`.
//!
//! ## Limits
//!
//! - Does not enforce the constraints; the selection strategy owns enforcement.

/// Constraints a transport selection must respect.
#[derive(Debug, Clone)]
pub struct EnvironmentConstraints {
	/// Allowed transport types (empty means all allowed)
	pub AllowedTransports: Vec<Type::TransportMessageEnum>,

	/// Forbidden transport types
	pub ForbiddenTransports: Vec<Type::TransportMessageEnum>,

	/// Maximum allowed latency in milliseconds
	pub MaximumLatencyMilliseconds: Option<u64>,

	/// Maximum allowed bandwidth in bytes per second
	pub MaximumBandwidthBytesPerSecond: Option<u64>,
}

mod ImplDefault;

use crate::Transport::{
	Environment::{PerformanceLevel, ReliabilityLevel},
	Type,
};
