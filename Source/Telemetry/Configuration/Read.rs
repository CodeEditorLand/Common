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

fn ReadBool(Key:&str, Fallback:bool) -> bool {
	match std::env::var(Key).ok().map(|V| V.to_lowercase()) {
		Some(V) => !matches!(V.as_str(), "false" | "0" | "off"),

		None => Fallback,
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
