//! # Transport::Policy::Identifier::Correlation: the generated identifier spelling of Correlation

/// The generated identifier spelling of one `Correlation::Enum` variant.
pub fn Fn(Value: Enum) -> &'static str {
	match Value {
		Enum::RequestIdentifier => "RequestIdentifier",

		Enum::CorrelationID => "CorrelationID",

		Enum::NumericID => "NumericID",

		Enum::MessageID => "MessageID",

		Enum::None => "None",
	}
}

use super::super::Vocabulary::Correlation::Enum;
