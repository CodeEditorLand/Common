//! # Transport::Environment::BrowserCapabilities: browser capability flags
//!
//! ## Contract
//!
//! - `Struct` records `WASMSupported`, `WebWorkerSupported`,
//!   `WebSocketSupported` and `SharedArrayBufferSupported`.
//! - `Default` sets `WASMSupported` to `cfg!(target_arch = "wasm32")` and the
//!   other three flags to `false`.
//!
//! ## Limits
//!
//! - Does not detect capabilities at runtime; callers set the flags.

/// Browser capabilities detection.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Whether WASM is supported.
	pub WASMSupported:bool,

	/// Whether a web worker is available.
	pub WebWorkerSupported:bool,

	/// Whether WebSocket is available.
	pub WebSocketSupported:bool,

	/// Whether SharedArrayBuffer is available.
	pub SharedArrayBufferSupported:bool,
}

impl Default for Struct {

	fn default() -> Self {
		Self {
			SharedArrayBufferSupported:false,

			WASMSupported:cfg!(target_arch = "wasm32"),

			WebSocketSupported:false,

			WebWorkerSupported:false,
		}
	}
}
