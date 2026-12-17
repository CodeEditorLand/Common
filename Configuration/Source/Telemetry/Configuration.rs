//! # Telemetry::Configuration: the runtime telemetry settings
//!
//! ## What this is
//!
//! The single reader of telemetry environment variables (`Authorize`, `Beam`,
//! `Brand`, `Report`, `Capture`, `Pipe`, `Emit`), so names and defaults live
//! in exactly one place; empty strings fall back, unset switches use the
//! fallback.
//!
//! ## What it refuses
//!
//! - An unreadable switch: a set variable whose value is not a recognised truth
//!   or falsehood (`flase`, empty) reads as `false`, never as the fallback, so
//!   a typo cannot open a gate.
//!
//! Implementation detail: `ReadString` and `ReadBool` are used by `Fn` alone.

/// Runtime telemetry configuration loaded from environment variables.
///
/// # Fields
/// * `Key` - PostHog API key (from `Authorize` env var).
/// * `Host` - PostHog host URL (from `Beam` env var; default `https://eu.i.posthog.com`).
/// * `Brand` - Brand identifier (from `Brand` env var).
/// * `Report` - Whether PostHog reporting is enabled (from `Report` env var).
/// * `Capture` - Master telemetry capture toggle (from `Capture` env var).
/// * `Pipe` - OTLP exporter endpoint (from `Pipe` env var; default `http://127.0.0.1:4318`).
/// * `Emit` - Whether OTLP emission is enabled (from `Emit` env var).
pub struct Struct {
	pub Key:String,

	pub Host:String,

	pub Brand:String,

	pub Report:bool,

	pub Capture:bool,

	pub Pipe:String,

	pub Emit:bool,
}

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
		Key:ReadString("Authorize", ""),

		Host:ReadString("Beam", "https://eu.i.posthog.com"),

		Brand:ReadString("Brand", ""),

		Report:ReadBool("Report", false),

		Capture:ReadBool("Capture", false),

		Pipe:ReadString("Pipe", "http://127.0.0.1:4318"),

		Emit:ReadBool("Emit", false),
	}
}

#[cfg(test)]
mod Test {

	use super::ParseBool;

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

	/// A typo, an empty string and an out-of-vocabulary number are not consent.
	/// The old reader treated every one of these as enabled.
	#[test]
	fn UnrecognisedIsNotConsent() {
		for Value in ["", "   ", "flase", "2", "maybe", "enabled", "n"] {
			assert_eq!(ParseBool(Value), None, "{Value:?} must not parse");
		}
	}
}
