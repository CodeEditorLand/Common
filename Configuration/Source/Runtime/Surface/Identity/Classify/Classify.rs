//! # Surface::Identity::Classify::Classify: select the surface family by prefix

/// Selects the surface family by prefix; `Other` when no known prefix matches.
pub fn Fn(Surface:&str) -> super::super::Kind::Enum {

	if Surface.starts_with("VSCodeAPI/") {
		super::super::Kind::Enum::VSCodeAPI
	} else if Surface.starts_with("ExtHostRPC/") {
		super::super::Kind::Enum::ExtHostRPC
	} else if Surface.starts_with("MainThreadRPC/") {
		super::super::Kind::Enum::MainThreadRPC
	} else if Surface.starts_with("Node/") {
		super::super::Kind::Enum::Node
	} else if Surface.starts_with("VSCode/") {
		super::super::Kind::Enum::VSCode
	} else {
		super::super::Kind::Enum::Other
	}
}
