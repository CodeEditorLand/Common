//! # Transport::Manifest::Entry::Vocabulary::Wire::Type: the existing transport family this wire belongs to

impl super::Enum {

	/// The existing transport family this wire belongs to.
	pub fn Type(&self) -> TransportType::Enum {
		match self {
			Self::gRPCNative | Self::gRPCWeb => TransportType::Enum::gRPC,

			Self::TauriIPC
			| Self::TauriChannel
			| Self::TauriEvents
			| Self::ElectronIPC => TransportType::Enum::IPC,

			Self::WebSocket | Self::None => TransportType::Enum::Unknown,
		}
	}
}

use crate::Transport::Type as TransportType;
