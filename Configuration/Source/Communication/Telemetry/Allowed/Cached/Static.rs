//! # Telemetry::Allowed::Cached::Static: one-slot cache of the parsed configuration

/// One-slot cache of the parsed configuration, filled on the first `Fn` call.
pub(super) static Static: OnceLock<Configuration::TelemetryConfigurationRow> =
	OnceLock::new();

use std::sync::OnceLock;

use crate::Telemetry::Configuration;
