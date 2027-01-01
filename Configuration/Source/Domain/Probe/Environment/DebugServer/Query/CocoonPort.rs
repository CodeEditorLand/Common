//! # Common::Probe::DebugServer::CocoonPort: the Cocoon proxy port

/// The Cocoon proxy port: `DebugServerPortCocoon`, default `DefaultPortCocoon`.
pub fn Fn() -> u16 {

	Hosted::Environment::Read::String(
		super::super::Constants::PortCocoonVariable::Const,
	)
	.and_then(|Port| Port.parse().ok())
	.unwrap_or(super::super::Constants::DefaultPortCocoon::Const)
}
