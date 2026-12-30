//! # Transport::Environment::BrowserCapabilities::Default: Struct implementation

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

use super::Struct;
