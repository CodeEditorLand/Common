//! # Transport::Correlation::UUID::GeneratorTrait: Struct implementation

impl Generator::CorrelationGenerator for CorrelationUUIDRow {
	fn Generate() -> super::super::TimeCorrelationType {
		Hosted::Identity::UUID::Mint()
	}
}

use crate::Transport::Correlation::Generator;
use super::CorrelationUUIDRow;
