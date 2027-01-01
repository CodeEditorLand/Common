//! # Environment::Values::DTO::LogLevel: The extension host log level

/// The extension host log level.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum DTOLogLevel {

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

use serde::{Deserialize, Serialize};
