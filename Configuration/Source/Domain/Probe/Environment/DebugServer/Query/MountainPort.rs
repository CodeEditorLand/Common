//! # Common::Probe::DebugServer::MountainPort: the Mountain listener port

/// The Mountain listener port: `DebugServerPortMountain`, then
/// `DebugServerPort`, default `DefaultPortMountain`.
pub fn Fn() -> u16 {

	Hosted::Environment::Read::String(
		super::super::Constants::PortMountainVariable::Const,
	)
	.or_else(|| {
		Hosted::Environment::Read::String(
			super::super::Constants::PortVariable::Const,
		)
	})
	.and_then(|Port| Port.parse().ok())
	.unwrap_or(super::super::Constants::DefaultPortMountain::Const)
}
