//! # Probe::Terminal::WindowsPath::EnvOr: Reads `Variable`, falling back to `Fallback` when unset

/// Reads `Variable`, falling back to `Fallback` when unset.
pub(super) fn Fn(Variable:&str, Fallback:&str) -> String {

	std::env::var(Variable).unwrap_or_else(|_| Fallback.to_string())
}
