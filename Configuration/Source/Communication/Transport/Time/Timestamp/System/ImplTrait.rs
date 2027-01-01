//! # Transport::Timestamp::System::GeneratorTrait: Struct implementation

impl Generator::TimestampGeneratorTrait for TimestampSystem {

	fn Now() -> super::super::TimeTimestamp {
		Hosted::Time::Now_Micros::Fn() as super::super::TimeTimestamp
	}
}

use crate::Transport::Timestamp::Generator;

use super::TimestampSystem;
