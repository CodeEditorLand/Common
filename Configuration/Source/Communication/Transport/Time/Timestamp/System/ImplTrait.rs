//! # Transport::Timestamp::System::GeneratorTrait: Struct implementation

impl Generator::Trait for Struct {

	fn Now() -> super::super::Type {
		Hosted::Time::Now_Micros::Fn() as super::super::Type
	}
}

use crate::Transport::Timestamp::Generator;

use super::Struct;
