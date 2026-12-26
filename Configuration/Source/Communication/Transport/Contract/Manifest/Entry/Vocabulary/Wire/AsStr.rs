//! # Transport::Manifest::Entry::Vocabulary::Wire::AsStr: the wire's declared spelling

impl super::Enum {

	/// The wire's declared spelling.
	pub fn AsStr(&self) -> &'static str {
		match self {
			Self::gRPCNative => "GrpcNative",

			Self::gRPCWeb => "GrpcWeb",

			Self::TauriIPC => "TauriIPC",

			Self::TauriChannel => "TauriChannel",

			Self::TauriEvents => "TauriEvents",

			Self::WebSocket => "WebSocket",

			Self::ElectronIPC => "ElectronIPC",

			Self::None => "None",
		}
	}
}
