//! # Transport::Policy::Identifier::Framing: the generated identifier spelling of Framing

/// The generated identifier spelling of one `Framing::Enum` variant.
pub fn Fn(Value: Enum) -> &'static str {
	match Value {
		Enum::gRPCLengthPrefixed => "gRPCLengthPrefixed",

		Enum::LengthPrefixed => "LengthPrefixed",

		Enum::StructuredMessage => "StructuredMessage",
	}
}

use super::super::Vocabulary::Framing::Enum;
