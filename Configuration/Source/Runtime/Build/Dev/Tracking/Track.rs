//! # Build::Dev::Tracking::Track: Resolve `__TRACK_DISPOSABLES__` for one environment

use std::collections::HashMap;

/// Provider::Resolve::Fn `__TRACK_DISPOSABLES__` for one environment.
pub fn Fn(Env:&HashMap<String, String>) -> bool {
	if let Some(super::super::Provider::Value::Fn) =
		Env.get("__TRACK_DISPOSABLES__").and_then(|Each| super::super::Provider::Parse::Fn(Each))
	{
		return super::super::Provider::Value::Fn;
	}

	super::super::Provider::Resolve::Fn(Env)
}
