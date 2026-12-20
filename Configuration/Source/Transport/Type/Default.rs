//! # Transport::Type::Default: the environment detector
//!
//! ## Contract
//!
//! - `DetectBestTransport() -> Enum`: returns `WASM` on `wasm32` and `gRPC`
//!   otherwise (mechanism: `cfg(target_arch)`).
//! - `IsTransportAvailable(Enum) -> bool`: `gRPC` is always available, `IPC` on
//!   Unix/Windows, `WASM` on `wasm32`, and `Unknown` never.
//! - `ListAvailableTransports() -> Vec<Enum>` and `ListAvailable() ->
//!   Vec<Enum>`: list the available kinds in `gRPC`, `IPC`, `WASM` order.
//! - `DetectEnvironment() -> Info::Struct`: reports `Platform::Current`,
//!   `IsDesktop = !wasm32`, and on `wasm32` `IsWeb = true` with default browser
//!   capabilities.
//!
//! ## Limits
//!
//! - Availability is a compile-time target decision, not a runtime probe.
//! - `DetectEnvironment` never inspects the actual host beyond `cfg`.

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

/// Detects the host environment for `Type::Default::Struct`.
impl Struct {

	/// Detects the current environment information.
	pub fn DetectEnvironment() -> Info::Struct {
		let CurrentPlatform = Platform::Enum::Current();

		let IsDesktop = !cfg!(target_arch = "wasm32");

		let Environment = Info::Struct {
			BrowserCapabilities:None,

			IsDesktop,

			IsWeb:false,

			Platform:CurrentPlatform,
		};

		#[cfg(target_arch = "wasm32")]
		{
			Info::Struct {
				BrowserCapabilities:Some(BrowserCapabilities::Struct::default()),

				IsDesktop:false,

				IsWeb:true,
				..Environment
			}
		}

		#[cfg(not(target_arch = "wasm32"))]
		{
			Environment
		}
	}
}
