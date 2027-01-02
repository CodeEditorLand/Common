//! # Transport::Policy::Identifier::TransportCarrier: the generated identifier spelling of TransportCarrier

/// The generated identifier spelling of one `TransportCarrier::Enum` variant.
pub fn Fn(Value: Enum) -> &'static str {
	match Value {
		Enum::gRPC => "gRPC",

		Enum::WebSocket => "WebSocket",

		Enum::MessagePort => "MessagePort",

		Enum::TauriIPC => "TauriIPC",

		Enum::Stdio => "Stdio",

		Enum::IPC => "IPC",
	}
}

use super::super::Vocabulary::TransportCarrier::Enum;
