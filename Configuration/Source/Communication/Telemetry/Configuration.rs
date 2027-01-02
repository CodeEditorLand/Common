//! # Telemetry::Configuration: the runtime telemetry settings
//!
//! ## Contract
//!
//! - `Load::Fn() -> Struct`: reads the `Hosted::Environment::Typed` keys
//!   `Capture`, `Emit` and `Pipe` and the `Default_Pipe` default so the names
//!   and defaults live in one owner each.
//! - `Defaults::Default_Pipe`: the one local OTLP/HTTP collector endpoint every
//!   Rust and TypeScript host falls back to when `Pipe` is unset or empty;
//!   `Defaults::Render_TypeScript` projects the shared vocabulary/default into
//!   the generated Common TS helper.
//! - `MUST` fall back to the default when a string variable is unset or empty
//!   (mechanism: `ReadString::Fn` filters empty values).
//! - `MUST` treat an unset boolean variable as its fallback and a set but
//!   unrecognised value as `false`, never as the fallback (mechanism:
//!   `ReadBool::Fn` and `ParseBool::Fn`).
//! - Refuses an unrecognised switch value by reading it as `false` (mechanism:
//!   `ParseBool::Fn` returns `None` and `ReadBool::Fn` maps `None` to `false`).
//! - Callers use `Load::Fn` and `Defaults::Default_Pipe` directly; no `pub use` facades.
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

/// Shared telemetry keys, local endpoint and generated TypeScript vocabulary.
pub mod Defaults;

/// Reads one string variable, treating an unset or empty value as `Fallback`.
mod ReadString;

/// Parse one telemetry switch.
mod ParseBool;

/// Reads one boolean switch.
mod ReadBool;

/// Reads telemetry configuration from environment variables at runtime.
pub mod Load;

/// Proves `ParseBool` accepts the recognised truth and falsehood spellings and
/// refuses every other value.
#[cfg(test)]
mod Test;


