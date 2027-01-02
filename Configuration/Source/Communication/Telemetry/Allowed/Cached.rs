//! # Telemetry::Allowed::Cached: read the settings once
//!
//! ## Contract
//!
//! - `Fn() -> &'static Configuration::TelemetryConfigurationRow`: returns the
//!   telemetry configuration, reading `Configuration::Load::Fn` on the first call
//!   only.
//! - `MUST` return the same value on every call in one process (mechanism:
//!   `OnceLock::get_or_init`).
//!
//! ## Limits
//!
//! - Does not re-read the environment after the first call: a later change to
//!   `Capture`, `Emit` or `Pipe` is ignored.
//!
//! Implementation detail: `Static::Static` is the one-slot cache used by `Fn`
//! alone.

/// One-slot cache of the parsed configuration, filled on the first `Fn` call.
mod Static;

/// Returns the cached telemetry configuration, initializing it on first call
/// via `Configuration::Load::Fn()`.
pub fn Fn() -> &'static Configuration::TelemetryConfigurationRow {
	Static::Static.get_or_init(Configuration::Load::Fn)
}

use std::sync::OnceLock;

use crate::Telemetry::Configuration;
