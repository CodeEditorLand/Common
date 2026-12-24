//! # Build::Dev::Provider::Resolve: Resolve `__DEV__` for one environment

use std::collections::HashMap;

/// Resolve `__DEV__` for one environment.
pub fn Fn(Env:&HashMap<String, String>) -> bool {
	if let Some(super::Value::Fn) = Env.get("__DEV__").and_then(|Each| super::Parse::Fn(Each)) {
		return super::Value::Fn;
	}

	let Production =
		Env.get("NODE_ENV").map(String::as_str) == Some("production");

	let Debug = Env.get("TAURI_ENV_DEBUG").map(String::as_str) == Some("true");

	!Production || Debug
}
