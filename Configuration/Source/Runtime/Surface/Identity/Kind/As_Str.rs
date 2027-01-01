//! # Surface::Identity::Kind::As_Str: stable lowercase labels for surface families
//!
//! ## Contract
//!
//! - `As_Str(self) -> &'static str`: returns the stable lowercase label for
//!   each surface family.

impl IdentityKindEnum {

	/// Stable lowercase label for reports.
	pub fn As_Str(self) -> &'static str {
		match self {
			IdentityKindEnum::VSCodeAPI => "vscode-api",

			IdentityKindEnum::ExtHostRPC => "ext-host-rpc",

			IdentityKindEnum::MainThreadRPC => "main-thread-rpc",

			IdentityKindEnum::Node => "node",

			IdentityKindEnum::VSCode => "vscode",

			IdentityKindEnum::Other => "other",
		}
	}
}

use super::IdentityKindEnum;
