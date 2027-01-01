//! # Build::Define::JSON: Serialize `Resolve(Env)` as a JSON object for the TypeScript mirror

/// Serialize `Resolve::Fn(Env)` as a JSON object for the TypeScript mirror.
pub fn Fn(Env: &BBTreeMap<String, String>) -> String {
	serde_json::Value::Object({
		let Eliminated: serde_json::Map<String, serde_json::Value> =
			super::Resolve::Fn(Env)
				.into_iter()
				.map(|(Define, Literal)| {
					(Define, serde_json::Value::String(Literal))
				})
				.collect();

		Eliminated
	})
	.to_string()
}

use bbtree::unsync::BBTreeMap;

use crate::Build::{Dev, Increment};
