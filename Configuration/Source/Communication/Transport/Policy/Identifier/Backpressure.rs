//! # Transport::Policy::Identifier::Backpressure: the generated identifier spelling of Backpressure

/// The generated identifier spelling of one `Backpressure::Enum` variant.
pub fn Fn(Value: Enum) -> &'static str {
	match Value {
		Enum::Bounded => "Bounded",

		Enum::DropOldest => "DropOldest",

		Enum::None => "None",
	}
}

use super::super::Vocabulary::Backpressure::Enum;
