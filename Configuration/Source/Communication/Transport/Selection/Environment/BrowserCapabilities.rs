//! # Transport::Environment::BrowserCapabilities: browser capability flags
//!
//! ## Contract
//!
//! - `EnvironmentBrowserCapabilities` records `WASMSupported`,
//!   `WebWorkerSupported`, `WebSocketSupported` and
//!   `SharedArrayBufferSupported`.
//! - `Default` sets `WASMSupported` to `cfg!(target_arch = "wasm32")` and the
//!   other three flags to `false`.
//!
//! ## Limits
//!
//! - Does not detect capabilities at runtime; callers set the flags.

/// Browser capabilities detection.
#[derive(Debug, Clone)]
pub struct EnvironmentBrowserCapabilities {
	/// Whether WASM is supported.
	pub WASMSupported: bool,

	/// Whether a web worker is available.
	pub WebWorkerSupported: bool,

	/// Whether WebSocket is available.
	pub WebSocketSupported: bool,

	/// Whether SharedArrayBuffer is available.
	pub SharedArrayBufferSupported: bool,
}

mod ImplDefault;
