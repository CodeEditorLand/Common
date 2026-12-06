//! # Transport::Type::Default: the environment detector
//!
//! Reports what the current build target can actually carry: gRPC always, IPC
//! on a native OS, WASM only when compiled to `wasm32`.
//!
//! Exports: `Struct`.

use super::{Detector, Enum};
use super::Detector::Trait as _;

/// Default transport detector using environment detection.
pub struct Struct;

impl Struct {
	/// Lists all available transports (static convenience method).
	pub fn ListAvailable() -> Vec<Enum> {
		let Instance = Struct;

		Instance.ListAvailableTransports()
	}
}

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

use super::super::Environment::{BrowserCapabilities, Info, Platform};

/// Provides environment detection for Type::Default::Struct.
impl Struct {
	/// Detects the current environment information.
	pub fn DetectEnvironment() -> Info::Struct {
		let CurrentPlatform = Platform::Enum::Current();

		let IsDesktop = !cfg!(target_arch = "wasm32");

		let Environment = Info::Struct {
			Platform:CurrentPlatform,

			IsWeb:false,

			IsDesktop,

			BrowserCapabilities:None,
		};

		#[cfg(target_arch = "wasm32")]
		{
			Info::Struct {
				IsWeb:true,

				IsDesktop:false,

				BrowserCapabilities:Some(BrowserCapabilities::Struct::default()),
				..Environment
			}
		}

		#[cfg(not(target_arch = "wasm32"))]
		{
			Environment
		}
	}
}

