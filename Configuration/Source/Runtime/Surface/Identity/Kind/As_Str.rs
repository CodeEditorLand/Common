//! # Surface::Identity::Kind::As_Str: stable lowercase labels for surface families
//!
//! ## Contract
//!
//! - `As_Str(self) -> &'static str`: returns the stable lowercase label for
//!   each surface family.

impl Enum {

	/// Stable lowercase label for reports.
	pub fn As_Str(self) -> &'static str {
		match self {
			Enum::VSCodeAPI => "vscode-api",

			Enum::ExtHostRPC => "ext-host-rpc",

			Enum::MainThreadRPC => "main-thread-rpc",

			Enum::Node => "node",

			Enum::VSCode => "vscode",

			Enum::Other => "other",
		}
	}
}

use super::Enum;
