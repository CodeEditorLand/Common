//! # Build::Increment::Value: Resolve the canonical `__INCREMENT__` value from the process environment

/// Resolve the canonical `__INCREMENT__` value from the process environment.
///
/// Reads only the variables `Resolve` inspects instead of snapshotting the
/// entire process environment on every call.
pub fn Fn() -> String {

	let mut Env = BBTreeMap::new();

	for Key in ["__INCREMENT__", "Increment", "NODE_ENV"] {
		if let Some(Value) = Hosted::Environment::Read::String(Key) {
			Env.insert(Key.to_string(), Value);
		}
	}

	super::Resolve::Fn(&Env)
}

use bbtree::unsync::BBTreeMap;
