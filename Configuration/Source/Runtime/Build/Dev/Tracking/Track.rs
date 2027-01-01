//! # Build::Dev::Tracking::Track: Resolve `__TRACK_DISPOSABLES__` for one environment

/// Provider::Resolve::Fn `__TRACK_DISPOSABLES__` for one environment.
pub fn Fn(Env:&BBTreeMap<String, String>) -> bool {

	if let Some(Value) = Env
		.get("__TRACK_DISPOSABLES__")
		.and_then(|Each| super::super::Provider::Parse::Fn(Each))

	{
		return Value;
	}

	super::super::Provider::Resolve::Fn(Env)
}

use bbtree::unsync::BBTreeMap;
