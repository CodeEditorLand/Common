//! # Common::Probe::DebugServer::Active: whether the `DebugServer` variable asks for any layer

/// Whether the `DebugServer` variable asks for any layer at all.
pub fn Fn() -> bool {

	Hosted::Environment::Read::String(super::super::Constants::Variable::Const)
		.map(|Value| Value != "0" && !Value.is_empty())
		.unwrap_or(false)
}
