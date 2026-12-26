//! # Transport::Correlation::UUID::GeneratorTrait: Struct implementation

impl Generator::Trait for Struct {

	fn Generate() -> super::super::Type { uuid::Uuid::new_v4().to_string() }
}

use crate::Transport::Correlation::Generator;

use super::Struct;
