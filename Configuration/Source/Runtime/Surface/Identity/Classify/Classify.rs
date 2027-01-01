//! # Surface::Identity::Classify::Classify: select the surface family by prefix

/// Selects the surface family by prefix; `Other` when no known prefix matches.
pub fn Fn(Surface: &str) -> super::super::Kind::IdentityKindEnum {
	if Surface.starts_with("VSCodeAPI/") {
		super::super::Kind::IdentityKindEnum::VSCodeAPI
	} else if Surface.starts_with("ExtHostRPC/") {
		super::super::Kind::IdentityKindEnum::ExtHostRPC
	} else if Surface.starts_with("MainThreadRPC/") {
		super::super::Kind::IdentityKindEnum::MainThreadRPC
	} else if Surface.starts_with("Node/") {
		super::super::Kind::IdentityKindEnum::Node
	} else if Surface.starts_with("VSCode/") {
		super::super::Kind::IdentityKindEnum::VSCode
	} else {
		super::super::Kind::IdentityKindEnum::Other
	}
}
