//! # Transport::Policy::Identifier::EnvelopeKind: the generated identifier spelling of EnvelopeKind

/// The generated identifier spelling of one `EnvelopeKind::Enum` variant.
pub fn Fn(Value: Enum) -> &'static str {
	match Value {
		Enum::Vine => "Vine",

		Enum::JSONRPC => "JSONRPC",

		Enum::Tauri => "Tauri",

		Enum::JSONMessage => "JSONMessage",

		Enum::OpaqueBytes => "OpaqueBytes",
	}
}

use super::super::Vocabulary::EnvelopeKind::Enum;
