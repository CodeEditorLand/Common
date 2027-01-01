//! # Probe::Terminal::WindowsPath::EnvOr: Reads `Variable`, falling back to `Fallback` when unset

/// Reads `Variable`, falling back to `Fallback` when unset.
pub(super) fn Fn(Variable: &str, Fallback: &str) -> String {
	Hosted::Environment::Read::String(Variable)
		.unwrap_or_else(|| Fallback.to_string())
}
