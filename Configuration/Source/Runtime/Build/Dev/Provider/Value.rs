//! # Build::Dev::Provider::Value: Resolve `__DEV__` from the process environment

/// Provider::Resolve::Fn `__DEV__` from the process environment.
///
/// Reads only the three variables `Resolve` inspects instead of snapshotting
/// the entire process environment into a map on every call.
pub fn Fn() -> bool {

	let mut Env = HashMap::with_capacity(3);

	for Key in ["__DEV__", "NODE_ENV", "TAURI_ENV_DEBUG"] {
		if let Some(Value) = Hosted::Environment::Read::String(Key) {
			Env.insert(Key.to_string(), Value);
		}
	}

	super::Resolve::Fn(&Env)
}

use std::collections::HashMap;
