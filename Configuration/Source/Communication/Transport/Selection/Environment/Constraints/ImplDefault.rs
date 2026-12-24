//! # Transport::Environment::Constraints::Default: Struct implementation

use crate::Transport::Environment::{super::Type, PerformanceLevel, ReliabilityLevel};

use super::Struct;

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
