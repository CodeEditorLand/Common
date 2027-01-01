//! # Environment::Values::DTO::TelemetryConfiguration: The telemetry configuration the extension host exposes

/// The telemetry configuration the extension host exposes.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DTOTelemetryConfigurationRow {
	/// Whether telemetry is enabled.
	pub IsEnabled: bool,

	/// Whether the telemetry configuration is user-controlled.
	pub IsUserControlled: bool,
}

use serde::{Deserialize, Serialize};
