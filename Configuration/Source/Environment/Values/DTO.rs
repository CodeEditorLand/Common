//! # Environment::Values::DTO: `env` namespace data transfer objects
//!
//! ## Contract
//!
//! - `UiKind`: fixed discriminant enum mirroring VS Code's `UIKind`.
//! - `LogLevel`: fixed discriminant enum mirroring VS Code's `LogLevel`.
//! - `TelemetryConfiguration`: serializable telemetry state, fields serialised
//!   `camelCase`.
//! - `MUST NOT` renumber the enums: Cocoon reads the discriminants as a wire
//!   contract (mechanism: `#[repr(u8)]` and fixed assignments).
//! - Refuses an unknown discriminant on deserialization (mechanism: serde enum
//!   deserialization).
//!
//! ## Limits
//!
//! - Does not validate or persist telemetry consent: the host owns it.

use serde::{Deserialize, Serialize};

/// The kind of UI the extension host runs in.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum UiKind {
	/// A desktop window.
	Desktop = 1,

	/// A web browser.
	Web = 2,
}

/// The extension host log level.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LogLevel {
	/// Logging is off.
	Off = 0,

	/// Trace logging.
	Trace = 1,

	/// Debug logging.
	Debug = 2,

	/// Informational logging.
	Info = 3,

	/// Warning logging.
	Warning = 4,

	/// Error logging.
	Error = 5,
}

/// The telemetry configuration the extension host exposes.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryConfiguration {
	/// Whether telemetry is enabled.
	pub IsEnabled:bool,

	/// Whether the telemetry configuration is user-controlled.
	pub IsUserControlled:bool,
}
