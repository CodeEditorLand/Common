//! # Transport::Manifest::Entry::Vocabulary::Wire::Type: the existing transport family this wire belongs to

impl super::VocabularyWire {
	/// The existing transport family this wire belongs to.
	pub fn Type(&self) -> TransportType::TransportMessageEnum {
		match self {
			Self::gRPCNative | Self::gRPCWeb => {
				TransportType::TransportMessageEnum::gRPC
			},

			Self::TauriIPC
			| Self::TauriChannel
			| Self::TauriEvents
			| Self::ElectronIPC => TransportType::TransportMessageEnum::IPC,

			Self::WebSocket | Self::None => {
				TransportType::TransportMessageEnum::Unknown
			},
		}
	}
}

use crate::Transport::Type as TransportType;
