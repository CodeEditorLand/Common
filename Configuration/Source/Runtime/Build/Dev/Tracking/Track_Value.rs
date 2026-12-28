//! # Build::Dev::Tracking::Track_Value: Resolve `__TRACK_DISPOSABLES__` from the process environment

/// Provider::Resolve::Fn `__TRACK_DISPOSABLES__` from the process environment.
///
/// Reads only the variables `Track` and its `Resolve` fallback inspect instead
/// of snapshotting the entire process environment on every call.
pub fn Fn() -> bool {

	let mut Env = HashMap::with_capacity(4);

	for Key in
		["__TRACK_DISPOSABLES__", "__DEV__", "NODE_ENV", "TAURI_ENV_DEBUG"]
	{
		if let Some(Value) = Hosted::Environment::Read::String(Key) {
			Env.insert(Key.to_string(), Value);
		}
	}

	super::Track::Fn(&Env)
}

use std::collections::HashMap;
