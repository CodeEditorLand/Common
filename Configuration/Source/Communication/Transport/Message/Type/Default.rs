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
//! - `DetectEnvironment() -> Info::EnvironmentInfo`: reports
//!   `Platform::Current`, `IsDesktop = !wasm32`, and on `wasm32` `IsWeb = true`
//!   with default browser capabilities.
//!
//! ## Limits
//!
//! - Availability is a compile-time target decision, not a runtime probe.
//! - `DetectEnvironment` never inspects the actual host beyond `cfg`.

/// Default transport detector using environment detection.
pub struct TypeDefault;

mod DetectEnvironment;

mod ImplTrait;

mod ListAvailable;

use crate::Transport::Type::{
	Detector,
	Detector::TypeDetector as _,
	TransportMessageEnum,
};
