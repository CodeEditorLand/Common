//! # Transport::Policy::Identifier::ErrorShape: the generated identifier spelling of ErrorShape

/// The generated identifier spelling of one `ErrorShape::Enum` variant.
pub fn Fn(Value: Enum) -> &'static str {
	match Value {
		Enum::RPCError => "RPCError",

		Enum::JSONError => "JSONError",

		Enum::StructuredError => "StructuredError",

		Enum::OpaqueBytes => "OpaqueBytes",
	}
}

use super::super::Vocabulary::ErrorShape::Enum;
