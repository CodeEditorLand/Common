//! # Build::Dev::Provider::Value: Resolve `__DEV__` from the process environment

/// Provider::Resolve::Fn `__DEV__` from the process environment.
///
/// Reads only the three variables `Resolve` inspects instead of snapshotting
/// the entire process environment into a map on every call.
pub fn Fn() -> bool {

	let mut Env = BBTreeMap::new();

	for Key in ["__DEV__", "NODE_ENV", "TAURI_ENV_DEBUG"] {
		if let Some(Value) = Hosted::Environment::Read::String(Key) {
			Env.insert(Key.to_string(), Value);
		}
	}

	super::Resolve::Fn(&Env)
}

use bbtree::unsync::BBTreeMap;
