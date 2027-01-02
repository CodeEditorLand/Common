//! # Telemetry::Configuration: the runtime telemetry settings
//!
//! ## Contract
//!
//! - `Load::Fn() -> Struct`: reads the three environment variables `Capture`,
//!   `Emit` and `Pipe` so the names and defaults live in one place.
//! - `Default_Pipe`: the one local OTLP/HTTP collector endpoint every Rust
//!   and TypeScript host falls back to when `Pipe` is unset or empty.
//! - `MUST` fall back to the default when a string variable is unset or empty
//!   (mechanism: `ReadString::Fn` filters empty values).
//! - `MUST` treat an unset boolean variable as its fallback and a set but
//!   unrecognised value as `false`, never as the fallback (mechanism:
//!   `ReadBool::Fn` and `ParseBool::Fn`).
//! - Refuses an unrecognised switch value by reading it as `false` (mechanism:
//!   `ParseBool::Fn` returns `None` and `ReadBool::Fn` maps `None` to `false`).
//! - The flat `Configuration::Fn` alias keeps direct callers working.
//!
//! ## Limits
//!
//! - Does not cache: every `Fn()` call re-reads the environment;
//!   `Allowed::Cached` owns the one-shot read.
//! - Recognises only `true`/`1`/`on`/`yes` and `false`/`0`/`off`/`no`,
//!   case-insensitive and trimmed; anything else is `false`.
//!
//! Implementation detail: `ReadString::Fn`, `ParseBool::Fn` and `ReadBool::Fn`
//! are used by `Load::Fn` alone; `ParseBool::Fn` is also exercised by the test
//! module.

/// The local OTLP/HTTP collector endpoint used when `Pipe` is unset or empty.
pub const Default_Pipe: &str = "http://127.0.0.1:4318";

/// Runtime telemetry configuration loaded from environment variables.
pub struct TelemetryConfigurationRow {
	/// Master telemetry capture toggle, read from `Capture`; default `false`.
	pub Capture: bool,

	/// OTLP exporter endpoint, read from `Pipe`; default
	/// `Default_Pipe`.
	pub Pipe: String,

	/// Whether OTLP emission is enabled, read from `Emit`; default `false`.
	pub Emit: bool,
}

/// Reads one string variable, treating an unset or empty value as `Fallback`.
mod ReadString;

/// Parse one telemetry switch.
mod ParseBool;

/// Reads one boolean switch.
mod ReadBool;

/// Reads telemetry configuration from environment variables at runtime.
mod Load;

/// Proves `ParseBool` accepts the recognised truth and falsehood spellings and
/// refuses every other value.
#[cfg(test)]
mod Test;

pub use Load::Fn;
