//! # Build::Define::Json: Serialize `Resolve(Env)` as a JSON object for the TypeScript mirror

/// Serialize `Resolve::Fn(Env)` as a JSON object for the TypeScript mirror.
pub fn Fn(Env:&HashMap<String, String>) -> String {
	let Map:serde_json::Map<String, serde_json::Value> = super::Resolve::Fn(Env)
		.into_iter()
		.map(|(Define, Literal)| (Define, serde_json::Value::String(Literal)))
		.collect();

	serde_json::Value::Object(Map).to_string()
}

use std::collections::HashMap;
use crate::Build::{Dev, Increment};
