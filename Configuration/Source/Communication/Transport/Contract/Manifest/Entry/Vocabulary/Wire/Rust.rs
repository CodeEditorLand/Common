//! # Transport::Manifest::Entry::Vocabulary::Wire::Rust: the Rust variant spelling

impl super::VocabularyWire {

	/// The Rust variant spelling used by generated Rust code.
	pub fn Rust(&self) -> &'static str {
		match self {
			Self::gRPCNative => "gRPCNative",

			Self::gRPCWeb => "gRPCWeb",

			Self::TauriIPC => "TauriIPC",

			Self::TauriChannel => "TauriChannel",

			Self::TauriEvents => "TauriEvents",

			Self::WebSocket => "WebSocket",

			Self::ElectronIPC => "ElectronIPC",

			Self::None => "None",
		}
	}
}
