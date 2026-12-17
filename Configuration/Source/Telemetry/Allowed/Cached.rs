//! # Telemetry::Allowed::Cached: read the settings once
//!
//! ## What this is
//!
//! The one reader of `Configuration::Read::Fn`, so every gate below shares a
//! single `OnceLock` and a single environment read.
//!
//! ## What it refuses
//!
//! - A second read: the `OnceLock` initializes once per process; later calls
//!   return the cached configuration.
//!
//! Implementation detail: `Static` is the one-slot cache used by `Fn` alone.

use std::sync::OnceLock;

use crate::Telemetry::Configuration;

static Static:OnceLock<Configuration::Struct> = OnceLock::new();

/// Returns the cached telemetry configuration, initializing it on first call
/// via `Configuration::Read::Fn()`.
pub fn Fn() -> &'static Configuration::Struct {
	Static.get_or_init(Configuration::Read::Fn)
}
