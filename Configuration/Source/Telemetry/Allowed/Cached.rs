//! # Telemetry::Allowed::Cached: read the settings once
//!
//! ## Contract
//!
//! - `Fn() -> &'static Configuration::Struct`: returns the telemetry
//!   configuration, reading `Configuration::Fn` on the first call only.
//! - `MUST` return the same value on every call in one process (mechanism:
//!   `OnceLock::get_or_init`).
//!
//! ## Limits
//!
//! - Does not re-read the environment after the first call: a later change to
//!   `Capture`, `Emit`, `Report` or `Key` is ignored.
//!
//! Implementation detail: `Static` is the one-slot cache used by `Fn` alone.

use std::sync::OnceLock;

use crate::Telemetry::Configuration;

/// One-slot cache of the parsed configuration, filled on the first `Fn` call.
static Static:OnceLock<Configuration::Struct> = OnceLock::new();

/// Returns the cached telemetry configuration, initializing it on first call
/// via `Configuration::Fn()`.
pub fn Fn() -> &'static Configuration::Struct {
	Static.get_or_init(Configuration::Fn)
}
