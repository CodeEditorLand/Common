//! # Telemetry::Configuration::Load: reads telemetry configuration from environment variables at runtime

/// Reads telemetry configuration from environment variables at runtime.
pub fn Fn() -> super::TelemetryConfigurationRow {
	super::TelemetryConfigurationRow {
		Capture: super::ReadBool::Fn(Hosted::Environment::Typed::Capture, false),

		Emit: super::ReadBool::Fn(Hosted::Environment::Typed::Emit, false),

		Pipe: super::ReadString::Fn(Hosted::Environment::Typed::Pipe, super::Defaults::Default_Pipe),
	}
}
