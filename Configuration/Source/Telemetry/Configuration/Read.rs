//! # Telemetry::Configuration::Read: read the configuration from the env
//!
//! One reader, so the variable names and their defaults exist in exactly one
//! place.
//!
//! Implementation detail: `ReadString` and `ReadBool` are used by `Fn` alone.
//!
//! Exports: `Fn`.

use super::Struct;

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
mod Tests {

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
