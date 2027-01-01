//! # Telemetry::Configuration::Load: reads telemetry configuration from environment variables at runtime

/// Reads telemetry configuration from environment variables at runtime.
pub fn Fn() -> super::TelemetryConfigurationRow {
	super::TelemetryConfigurationRow {
		Capture: super::ReadBool::Fn("Capture", false),

		Emit: super::ReadBool::Fn("Emit", false),

		Pipe: super::ReadString::Fn("Pipe", "http://127.0.0.1:4318"),
	}
}
