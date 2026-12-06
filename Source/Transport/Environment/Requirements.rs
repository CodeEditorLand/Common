//! # Transport::Environment::TransportRequirements: what a selection requires
//!
//! Exports: `Struct`.

use super::PerformanceLevel;
use super::ReliabilityLevel;

#[derive(Debug, Clone)]
pub struct Struct {
	/// Whether bidirectional streaming is required
	pub StreamingRequired:bool,

	/// Whether cross-process communication is needed
	pub CrossProcess:bool,

	/// Whether cross-network communication is needed
	pub CrossNetwork:bool,

	/// Performance requirement level
	pub Performance:PerformanceLevel::Enum,

	/// Reliability requirement level
	pub Reliability:ReliabilityLevel::Enum,

	/// Maximum acceptable latency in milliseconds (optional)
	pub MaximumLatencyMilliseconds:Option<u64>,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			StreamingRequired:false,

			CrossProcess:false,

			CrossNetwork:false,

			Performance:PerformanceLevel::Enum::Medium,

			Reliability:ReliabilityLevel::Enum::Medium,

			MaximumLatencyMilliseconds:None,
		}
	}
}

/// Performance requirement level.
