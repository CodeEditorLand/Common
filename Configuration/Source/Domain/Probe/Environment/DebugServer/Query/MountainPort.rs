//! # Common::Probe::DebugServer::MountainPort: the Mountain listener port

/// The Mountain listener port: `DebugServerPortMountain`, then
/// `DebugServerPort`, default `DefaultPortMountain`.
pub fn Fn() -> u16 {

	std::env::var(super::super::Constants::PortMountainVariable::Const)
		.or_else(|_| {
			std::env::var(super::super::Constants::PortVariable::Const)
		})
		.ok()
		.and_then(|Port| Port.parse().ok())
		.unwrap_or(super::super::Constants::DefaultPortMountain::Const)
}
