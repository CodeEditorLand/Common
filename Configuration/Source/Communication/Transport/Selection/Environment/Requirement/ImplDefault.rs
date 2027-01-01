//! # Transport::Environment::Requirement::Default: Struct implementation

impl Default for EnvironmentRequirement {
	fn default() -> Self {
		Self {
			CrossNetwork: false,

			CrossProcess: false,

			MaximumLatencyMilliseconds: None,

			Performance: PerformanceLevel::EnvironmentPerformanceLevel::Medium,

			Reliability: ReliabilityLevel::EnvironmentReliabilityLevel::Medium,

			StreamingRequired: false,
		}
	}
}

use crate::Transport::Environment::{PerformanceLevel, ReliabilityLevel};
use super::EnvironmentRequirement;
