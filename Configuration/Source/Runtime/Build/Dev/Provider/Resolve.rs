//! # Build::Dev::Provider::Resolve: Resolve `__DEV__` for one environment

/// Resolve `__DEV__` for one environment.
pub fn Fn(Env:&BBTreeMap<String, String>) -> bool {

	if let Some(Value) =
		Env.get("__DEV__").and_then(|Each| super::Parse::Fn(Each))

	{
		return Value;
	}

	!(Env.get("NODE_ENV").map(String::as_str) == Some("production"))

		|| (Env.get("TAURI_ENV_DEBUG").map(String::as_str) == Some("true"))
}

use bbtree::unsync::BBTreeMap;
