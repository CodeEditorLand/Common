//! # Telemetry::Allowed::Cached::Static: one-slot cache of the parsed configuration

use std::sync::OnceLock;

use crate::Telemetry::Configuration;

/// One-slot cache of the parsed configuration, filled on the first `Fn` call.
pub(super) static Static:OnceLock<Configuration::Struct> = OnceLock::new();
