//! # Transport::Type::Default: the environment detector
//!
//! ## What this is
//!
//! The default `Detector::Trait` implementation reporting what the build
//! target can carry: gRPC always, IPC on Unix/Windows, WASM only on
//! `wasm32`; `ListAvailable` is the static convenience.
//!
//! ## What it refuses
//!
//! - A transport the target cannot carry: `IsTransportAvailable` returns
//!   `false`, and the best transport falls back to `gRPC` (or `WASM` on
//!   `wasm32`).

use super::{Detector, Detector::Trait as _, Enum};

/// Default transport detector using environment detection.
pub struct Struct;

impl Struct {
	/// Lists all available transports (static convenience method).
	pub fn ListAvailable() -> Vec<Enum> { Struct.ListAvailableTransports() }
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
