//! # Transport::Policy::Vocabulary::TransportCarrier::As_Str: canonical carrier spelling

impl super::Enum {
	/// Canonical carrier spelling.
	pub const fn As_Str(self) -> &'static str {
		match self {
			Self::gRPC => "gRPC",

			Self::WebSocket => "WebSocket",

			Self::MessagePort => "MessagePort",

			Self::TauriIPC => "TauriIPC",

			Self::Stdio => "stdio",

			Self::IPC => "IPC",
		}
	}
}
