//! # Build::Dev::Provider: development-flag parsing, resolution and value

/// Parse a provided boolean environment value.
pub(super) mod Parse;

/// Resolve `__DEV__` for one environment.
pub mod Resolve;

/// Provider::Resolve::Fn `__DEV__` from the process environment.
pub mod Value;
