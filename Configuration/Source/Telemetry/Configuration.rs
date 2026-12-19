//! # Telemetry::Configuration: the runtime telemetry settings
//!
//! ## Contract
//!
//! - `Fn() -> Struct`: reads the seven environment variables `Authorize`
//!   (`Key`), `Beam` (`Host`), `Brand`, `Report`, `Capture`, `Pipe` and `Emit`
//!   so the names and defaults live in one place.
//! - `MUST` fall back to the default when a string variable is unset or empty
//!   (mechanism: `ReadString` filters empty values).
//! - `MUST` treat an unset boolean variable as its fallback and a set but
//!   unrecognised value as `false`, never as the fallback (mechanism:
//!   `ReadBool` and `ParseBool`).
//! - Refuses an unrecognised switch value by reading it as `false`
//!   (mechanism: `ParseBool` returns `None` and `ReadBool` maps `None` to
//!   `false`).
//!
//! ## Limits
//!
//! - Does not cache: every `Fn()` call re-reads the environment;
//!   `Allowed::Cached` owns the one-shot read.
//! - Recognises only `true`/`1`/`on`/`yes` and `false`/`0`/`off`/`no`,
//!   case-insensitive and trimmed; anything else is `false`.
//!
//! Implementation detail: `ReadString`, `ParseBool` and `ReadBool` are used by
//! `Fn` alone; `ParseBool` is also exercised by the test module.

/// Runtime telemetry configuration loaded from environment variables.
pub struct Struct {
	/// PostHog API key, read from `Authorize`; empty when unset or empty.
	pub Key:String,

	/// PostHog host URL, read from `Beam`; default
	/// `https://eu.i.posthog.com`.
	pub Host:String,

	/// Brand identifier, read from `Brand`; empty when unset or empty.
	pub Brand:String,

	/// Whether PostHog reporting is enabled, read from `Report`; default
	/// `false`.
	pub Report:bool,

	/// Master telemetry capture toggle, read from `Capture`; default `false`.
	pub Capture:bool,

	/// OTLP exporter endpoint, read from `Pipe`; default
	/// `http://127.0.0.1:4318`.
	pub Pipe:String,

	/// Whether OTLP emission is enabled, read from `Emit`; default `false`.
	pub Emit:bool,
}

/// Reads one string variable, treating an unset or empty value as `Fallback`.
fn ReadString(Key:&str, Fallback:&str) -> String {
	std::env::var(Key)
		.ok()
		.filter(|V| !V.is_empty())
		.unwrap_or_else(|| Fallback.to_string())
}

/// Parse one telemetry switch.
///
/// Returns `None` for a value that is neither a recognised truth nor a
/// recognised falsehood. An unrecognised value must never open a gate: a typo
/// (`flase`) or an empty string is not consent.
fn ParseBool(Value:&str) -> Option<bool> {
	match Value.trim().to_ascii_lowercase().as_str() {
		"true" | "1" | "on" | "yes" => Some(true),

		"false" | "0" | "off" | "no" => Some(false),

		_ => None,
	}
}

/// Reads one boolean switch: unset uses `Fallback`, a set value is parsed by
/// `ParseBool`, and an unrecognised value reads as `false`.
fn ReadBool(Key:&str, Fallback:bool) -> bool {
	match std::env::var(Key) {
		Ok(Value) => {
			// Unreadable means disabled, not the fallback: an operator who set
			// the variable at all asked for an explicit answer, and an answer
			// this reader cannot parse is not permission to emit.
			ParseBool(&Value).unwrap_or(false)
		},

		Err(_) => Fallback,
	}
}

/// Reads telemetry configuration from environment variables at runtime.
pub fn Fn() -> Struct {
	Struct {
		Brand:ReadString("Brand", ""),

		Capture:ReadBool("Capture", false),

		Emit:ReadBool("Emit", false),

		Host:ReadString("Beam", "https://eu.i.posthog.com"),

		Key:ReadString("Authorize", ""),

		Pipe:ReadString("Pipe", "http://127.0.0.1:4318"),

		Report:ReadBool("Report", false),
	}
}

/// Proves `ParseBool` accepts the recognised truth and falsehood spellings and
/// refuses every other value.
#[cfg(test)]
mod Test {
	use super::ParseBool;

	/// `true`, `1`, `on`, `yes` in any case and with surrounding space parse
	/// as `Some(true)`.
	#[test]
	fn RecognisedTruths() {
		for Value in ["true", "TRUE", "True", "1", "on", "yes", "  true  "] {
			assert_eq!(
				ParseBool(Value),
				Some(true),
				"{Value:?} should be true"
			);
		}
	}

	/// `false`, `0`, `off`, `no` in any case and with surrounding space parse
	/// as `Some(false)`.
	#[test]
	fn RecognisedFalsehoods() {
		for Value in ["false", "FALSE", "0", "off", "no", " false "] {
			assert_eq!(
				ParseBool(Value),
				Some(false),
				"{Value:?} should be false"
			);
		}
	}

	/// A typo, an empty string and an out-of-vocabulary number are not
	/// consent: each parses to `None`.
	#[test]
	fn UnrecognisedIsNotConsent() {
		for Value in ["", "   ", "flase", "2", "maybe", "enabled", "n"] {
			assert_eq!(ParseBool(Value), None, "{Value:?} must not parse");
		}
	}
}
