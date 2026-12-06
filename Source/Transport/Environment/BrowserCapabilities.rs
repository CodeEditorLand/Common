//! # Transport::Environment::BrowserCapabilities: browser capability flags
//!
//! Exports: `Struct`.

/// Browser capabilities detection.
#[derive(Debug, Clone)]
pub struct Struct {
	pub WASMSupported:bool,

	pub WebWorkerSupported:bool,

	pub WebSocketSupported:bool,

	pub SharedArrayBufferSupported:bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			WASMSupported:cfg!(target_arch = "wasm32"),

			WebWorkerSupported:false,

			WebSocketSupported:false,

			SharedArrayBufferSupported:false,
		}
	}
}

/// Transport requirements for selection.
