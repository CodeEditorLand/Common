//! # Transport::Environment::BrowserCapabilities: browser capability flags
//!
//! ## What this is
//!
//! Browser capability detection flags: WASM (defaulting to
//! `cfg!(target_arch = "wasm32")`), WebWorker, WebSocket and SharedArrayBuffer.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain data struct; detection callers set
//!   the flags.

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
			SharedArrayBufferSupported:false,

			WASMSupported:cfg!(target_arch = "wasm32"),

			WebSocketSupported:false,

			WebWorkerSupported:false,
		}
	}
}
