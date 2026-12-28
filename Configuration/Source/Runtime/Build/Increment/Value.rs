//! # Build::Increment::Value: Resolve the canonical `__INCREMENT__` value from the process environment

/// Resolve the canonical `__INCREMENT__` value from the process environment.
///
/// Reads only the variables `Resolve` inspects instead of snapshotting the
/// entire process environment on every call.
pub fn Fn() -> String {

	let mut Env = HashMap::with_capacity(3);

	for Key in ["__INCREMENT__", "Increment", "NODE_ENV"] {
		if let Some(Value) = Hosted::Environment::Read::String(Key) {
			Env.insert(Key.to_string(), Value);
		}
	}

	super::Resolve::Fn(&Env)
}

use std::{
	collections::HashMap,
	time::{SystemTime, UNIX_EPOCH},
};
