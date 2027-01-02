//! # Transport::Policy::Identifier::Cancellation: the generated identifier spelling of Cancellation

/// The generated identifier spelling of one `Cancellation::Enum` variant.
pub fn Fn(Value: Enum) -> &'static str {
	match Value {
		Enum::gRPCCancel => "gRPCCancel",

		Enum::TauriCancelEnvelope => "TauriCancelEnvelope",

		Enum::None => "None",
	}
}

use super::super::Vocabulary::Cancellation::Enum;
