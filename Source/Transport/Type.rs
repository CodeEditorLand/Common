//! # Transport::Type: which mechanism carries the message
//!
//! Exports: `Enum`.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Transport type enumeration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Enum {
	/// gRPC over HTTP/2
	gRPC,

	/// Native inter-process communication (Unix sockets, named pipes)
	IPC,

	/// WebAssembly/WebWorker transport (browser)
	WASM,

	/// Unknown or unspecified transport
	Unknown,
}

impl Enum {
	/// Returns the string representation of this transport type.
	pub fn AsString(&self) -> &'static str {
		match self {
			Self::gRPC => "gRPC",

			Self::IPC => "IPC",

			Self::WASM => "WASM",

			Self::Unknown => "unknown",
		}
	}
}

impl fmt::Display for Enum {
	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.AsString())
	}
}

impl std::str::FromStr for Enum {
	type Err = anyhow::Error;

	fn from_str(Input:&str) -> Result<Self, Self::Err> {
		match Input.to_lowercase().as_str() {
			"grpc" => Ok(Self::gRPC),

			"ipc" => Ok(Self::IPC),

			"wasm" => Ok(Self::WASM),

			"unknown" => Ok(Self::Unknown),

			_ => Err(anyhow::anyhow!("Unknown transport type: {}", Input)),
		}
	}
}

/// The default environment detector.
pub mod Default;

/// The detector contract.
pub mod Detector;

/// Enum round-trip and detector tests.
#[cfg(test)]
pub mod Tests;
