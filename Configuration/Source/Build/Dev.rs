//! # Build::Dev: the single Rust provider for the dev-only defines
//!
//! ## Contract
//!
//! - `Resolve(Env) -> bool`: returns a non-empty `Env["__DEV__"]` parsed as
//!   `"true"`/`"false"` verbatim; otherwise `true` unless `NODE_ENV=production`
//!   and `TAURI_ENV_DEBUG` is not `"true"`.
//! - `Track(Env) -> bool`: the same with `Env["__TRACK_DISPOSABLES__"]` first,
//!   falling back to `Resolve(Env)`.
//! - `Value()` / `Track_Value()`: resolve over the current process environment.
//!   Rest Compile folds `__DEV__` and `__TRACK_DISPOSABLES__` as boolean
//!   literals; the Rust orchestrators pass the same `"true"`/`"false"` strings
//!   to Sky/Cocoon.
//! - `MUST` be the only place that decides the development derivation.
//!
//! ## Limits
//!
//! - A non-boolean `__DEV__`/`__TRACK_DISPOSABLES__` env value is ignored and
//!   recomputed from `NODE_ENV`/`TAURI_ENV_DEBUG`.

use std::collections::HashMap;

/// Parse a provided boolean environment value.
fn Parse(Value:&str) -> Option<bool> {
	match Value.trim() {
		"true" => Some(true),

		"false" => Some(false),

		_ => None,
	}
}

/// Resolve `__DEV__` for one environment.
pub fn Resolve(Env:&HashMap<String, String>) -> bool {
	if let Some(Value) = Env.get("__DEV__").and_then(|Each| Parse(Each)) {
		return Value;
	}

	let Production =
		Env.get("NODE_ENV").map(String::as_str) == Some("production");

	let Debug = Env.get("TAURI_ENV_DEBUG").map(String::as_str) == Some("true");

	!Production || Debug
}

/// Resolve `__DEV__` from the process environment.
pub fn Value() -> bool { Resolve(&std::env::vars().collect()) }

/// Resolve `__TRACK_DISPOSABLES__` for one environment.
pub fn Track(Env:&HashMap<String, String>) -> bool {
	if let Some(Value) =
		Env.get("__TRACK_DISPOSABLES__").and_then(|Each| Parse(Each))
	{
		return Value;
	}

	Resolve(Env)
}

/// Resolve `__TRACK_DISPOSABLES__` from the process environment.
pub fn Track_Value() -> bool { Track(&std::env::vars().collect()) }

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
	fn development_and_debug_are_true() {
		assert!(Resolve(&Env(&[("NODE_ENV", "development")])));

		assert!(Resolve(&Env(&[
			("NODE_ENV", "production"),
			("TAURI_ENV_DEBUG", "true")
		])));
	}

	#[test]
	fn production_without_debug_is_false() {
		assert!(!Resolve(&Env(&[("NODE_ENV", "production")])));
	}

	#[test]
	fn a_provided_value_wins_verbatim() {
		assert!(Resolve(&Env(&[("__DEV__", "true")])));

		assert!(!Resolve(&Env(&[
			("NODE_ENV", "development"),
			("__DEV__", "false")
		])));
	}

	#[test]
	fn tracking_prefers_its_own_value_and_falls_back_to_dev() {
		assert!(!Track(&Env(&[
			("NODE_ENV", "development"),
			("__TRACK_DISPOSABLES__", "false")
		])));

		assert!(Track(&Env(&[("NODE_ENV", "development")])));
	}
}
