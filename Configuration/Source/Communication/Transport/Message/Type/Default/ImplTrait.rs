//! # Transport::Type::Default::DetectorTrait: Struct implementation

impl Detector::Trait for Struct {

	fn DetectBestTransport(&self) -> Enum {
		#[cfg(target_arch = "wasm32")]
		{
			Enum::WASM
		}

		#[cfg(not(target_arch = "wasm32"))]
		{
			Enum::gRPC
		}
	}

	fn IsTransportAvailable(&self, TransportKind:Enum) -> bool {
		match TransportKind {
			Enum::gRPC => true,

			Enum::IPC => {
				#[cfg(any(unix, windows))]
				{
					true
				}

				#[cfg(not(any(unix, windows)))]
				{
					false
				}
			},

			Enum::WASM => {
				#[cfg(target_arch = "wasm32")]
				{
					true
				}

				#[cfg(not(target_arch = "wasm32"))]
				{
					false
				}
			},

			Enum::Unknown => false,
		}
	}

	fn ListAvailableTransports(&self) -> Vec<Enum> {
		let mut Available = Vec::new();

		if self.IsTransportAvailable(Enum::gRPC) {
			Available.push(Enum::gRPC);
		}

		if self.IsTransportAvailable(Enum::IPC) {
			Available.push(Enum::IPC);
		}

		if self.IsTransportAvailable(Enum::WASM) {
			Available.push(Enum::WASM);
		}

		Available
	}
}

use crate::Transport::Type::{Detector, Detector::Trait as _, Enum};

use super::Struct;
