//! # Transport::Environment::TransportRequirements: what a selection requires
//!
//! ## What this is
//!
//! The requirements a transport selection must satisfy: streaming,
//! cross-process and cross-network flags, performance and reliability levels
//! (default `Medium`), and optional maximum latency in milliseconds.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct with defaults; the
//!   selection strategy owns enforcement.

use super::{PerformanceLevel, ReliabilityLevel};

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
