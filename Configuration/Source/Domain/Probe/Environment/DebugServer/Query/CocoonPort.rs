//! # Common::Probe::DebugServer::CocoonPort: the Cocoon proxy port

/// The Cocoon proxy port: `DebugServerPortCocoon`, default `DefaultPortCocoon`.
pub fn Fn() -> u16 {

	std::env::var(super::super::Constants::PortCocoonVariable::Const)
		.ok()
		.and_then(|Port| Port.parse().ok())
		.unwrap_or(super::super::Constants::DefaultPortCocoon::Const)
}
