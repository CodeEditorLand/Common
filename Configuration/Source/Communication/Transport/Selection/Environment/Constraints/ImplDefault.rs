//! # Transport::Environment::Constraints::Default: Struct implementation

impl Default for EnvironmentConstraints {
	fn default() -> Self {
		Self {
			AllowedTransports: Vec::new(),

			ForbiddenTransports: Vec::new(),

			MaximumBandwidthBytesPerSecond: None,

			MaximumLatencyMilliseconds: None,
		}
	}
}

use crate::Transport::{
	Environment::{PerformanceLevel, ReliabilityLevel},
	Type,
};
use super::EnvironmentConstraints;
