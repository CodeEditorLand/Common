//! # Transport::Type::AsString: Enum method

use std::fmt;
use serde::{Deserialize, Serialize};

use super::Enum;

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
