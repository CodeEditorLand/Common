//! # Transport::Environment::Requirement::Default: Struct implementation

impl Default for Struct {

	fn default() -> Self {
		Self {
			CrossNetwork:false,

			CrossProcess:false,

			MaximumLatencyMilliseconds:None,

			Performance:PerformanceLevel::Enum::Medium,

			Reliability:ReliabilityLevel::Enum::Medium,

			StreamingRequired:false,
		}
	}
}

use crate::Transport::Environment::{PerformanceLevel, ReliabilityLevel};

use super::Struct;
