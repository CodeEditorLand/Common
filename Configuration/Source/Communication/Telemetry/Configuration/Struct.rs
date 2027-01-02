//! # Telemetry::Configuration::Struct: runtime telemetry configuration row

/// Runtime telemetry configuration loaded from environment variables.
pub struct Struct {
	/// Master telemetry capture toggle, read from `Capture`; default `false`.
	pub Capture: bool,

	/// OTLP exporter endpoint, read from `Pipe`; default `Default_Pipe::Const`.
	pub Pipe: String,

	/// Whether OTLP emission is enabled, read from `Emit`; default `false`.
	pub Emit: bool,
}
