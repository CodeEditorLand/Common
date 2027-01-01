//! # Transport::Type::Default::DetectorTrait: Struct implementation

impl Detector::TypeDetector for TypeDefault {
	fn DetectBestTransport(&self) -> TransportMessageEnum {
		#[cfg(target_arch = "wasm32")]
		{
			TransportMessageEnum::WASM
		}

		#[cfg(not(target_arch = "wasm32"))]
		{
			TransportMessageEnum::gRPC
		}
	}

	fn IsTransportAvailable(
		&self,

		TransportKind: TransportMessageEnum,
	) -> bool {
		match TransportKind {
			TransportMessageEnum::gRPC => true,

			TransportMessageEnum::IPC => {
				#[cfg(any(unix, windows))]
				{
					true
				}

				#[cfg(not(any(unix, windows)))]
				{
					false
				}
			},

			TransportMessageEnum::WASM => {
				#[cfg(target_arch = "wasm32")]
				{
					true
				}

				#[cfg(not(target_arch = "wasm32"))]
				{
					false
				}
			},

			TransportMessageEnum::Unknown => false,
		}
	}

	fn ListAvailableTransports(&self) -> Vec<TransportMessageEnum> {
		let mut Available = Vec::new();

		if self.IsTransportAvailable(TransportMessageEnum::gRPC) {
			Available.push(TransportMessageEnum::gRPC);
		}

		if self.IsTransportAvailable(TransportMessageEnum::IPC) {
			Available.push(TransportMessageEnum::IPC);
		}

		if self.IsTransportAvailable(TransportMessageEnum::WASM) {
			Available.push(TransportMessageEnum::WASM);
		}

		Available
	}
}

use crate::Transport::Type::{
	Detector,
	Detector::TypeDetector as _,
	TransportMessageEnum,
};
use super::TypeDefault;
