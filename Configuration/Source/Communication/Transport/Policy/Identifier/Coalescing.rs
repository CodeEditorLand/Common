//! # Transport::Policy::Identifier::Coalescing: the generated identifier spelling of Coalescing

/// The generated identifier spelling of one `Coalescing::Enum` variant.
pub fn Fn(Value: Enum) -> &'static str {
	match Value {
		Enum::MergeByKey => "MergeByKey",

		Enum::Bounded => "Bounded",

		Enum::None => "None",
	}
}

use super::super::Vocabulary::Coalescing::Enum;
