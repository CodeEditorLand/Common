//! # Build::Increment: the single Rust provider for `__INCREMENT__`
//!
//! ## Contract
//!
//! - `Resolve(Env) -> String`: returns a non-empty `Env["__INCREMENT__"]`
//!   verbatim (an orchestrator already resolved the whole build); otherwise the
//!   canonical value: `PRODUCTION-` or `DEVELOPMENT-` (by `NODE_ENV`) plus the
//!   trimmed `Increment` env when non-empty, else `"Unversioned"` in production
//!   or the current unix-millisecond stamp in development.
//! - `Value() -> String`: `Resolve` over the current process environment. Rest
//!   Compile folds this into every compiled module that references
//!   `__INCREMENT__`; Maintain Pages passes it to Sky's Astro build as the
//!   `__INCREMENT__` environment variable.
//! - `MUST` be the only place that decides the increment prefix and fallback.
//!
//! ## Limits
//!
//! - Does not compute the Rest-tree digest; callers supply the raw digest in
//!   `Increment`.
//! - The development fallback is wall-clock based, so two processes without a
//!   supplied `Increment` can differ; a supplied digest equalizes the build.

use std::{
	collections::HashMap,
	time::{SystemTime, UNIX_EPOCH},
};

/// Resolve the canonical `__INCREMENT__` value for one environment.
pub fn Resolve(Env:&HashMap<String, String>) -> String {
	if let Some(Resolved) = Env
		.get("__INCREMENT__")
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
	{
		return Resolved.to_string();
	}

	let Production =
		Env.get("NODE_ENV").map(String::as_str) == Some("production");

	let Supplied = Env
		.get("Increment")
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty());

	let Id = match Supplied {
		Some(Each) => Each.to_string(),

		None => {
			match Production {
				true => String::from("Unversioned"),

				false => {
					let Millis = SystemTime::now()
						.duration_since(UNIX_EPOCH)
						.map(|Each| Each.as_millis())
						.unwrap_or(0);

					Millis.to_string()
				},
			}
		},
	};

	format!(
		"{}-{Id}",
		match Production {
			true => "PRODUCTION",

			false => "DEVELOPMENT",
		}
	)
}

/// Resolve the canonical `__INCREMENT__` value from the process environment.
pub fn Value() -> String { Resolve(&std::env::vars().collect()) }

#[cfg(test)]
mod tests {
	use super::*;

	fn Env(Pairs:&[(&str, &str)]) -> HashMap<String, String> {
		Pairs
			.iter()
			.map(|(Key, Value)| (Key.to_string(), Value.to_string()))
			.collect()
	}

	#[test]
	fn supplied_digest_gets_the_environment_prefix() {
		assert_eq!(
			Resolve(&Env(&[
				("NODE_ENV", "development"),
				("Increment", "abc123")
			])),
			"DEVELOPMENT-abc123"
		);

		assert_eq!(
			Resolve(&Env(&[
				("NODE_ENV", "production"),
				("Increment", "def456")
			])),
			"PRODUCTION-def456"
		);
	}

	#[test]
	fn development_fallback_is_not_unversioned() {
		let Value = Resolve(&Env(&[("NODE_ENV", "development")]));

		assert!(Value.starts_with("DEVELOPMENT-"));

		assert_ne!(Value, "DEVELOPMENT-Unversioned");
	}

	#[test]
	fn production_fallback_is_unversioned() {
		assert_eq!(
			Resolve(&Env(&[("NODE_ENV", "production")])),
			"PRODUCTION-Unversioned"
		);
	}

	#[test]
	fn an_already_resolved_increment_wins_verbatim() {
		assert_eq!(
			Resolve(&Env(&[
				("NODE_ENV", "development"),
				("Increment", "raw-digest"),
				("__INCREMENT__", "DEVELOPMENT-already-resolved"),
			])),
			"DEVELOPMENT-already-resolved"
		);
	}
}
