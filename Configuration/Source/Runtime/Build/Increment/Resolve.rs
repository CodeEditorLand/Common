//! # Build::Increment::Resolve: Resolve the canonical `__INCREMENT__` value for one environment

/// Resolve the canonical `__INCREMENT__` value for one environment.
pub fn Fn(Env:&HashMap<String, String>) -> String {
	if let Some(Resolved) = Env
		.get("__INCREMENT__")
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty())
	{
		return Resolved.to_string();
	}

	let Production =
		Env.get("NODE_ENV").map(String::as_str) == Some("production");

	let Supplied = Env
		.get("Increment")
		.map(|Each| Each.trim())
		.filter(|Each| !Each.is_empty());

	let ID = match Supplied {
		Some(Each) => Each.to_string(),

		None => {
			match Production {
				true => String::from("Unversioned"),

				false => {
					Hosted::Time::Now_Millis::Fn().to_string()
				},
			}
		},
	};

	format!(
		"{}-{ID}",
		match Production {
			true => "PRODUCTION",

			false => "DEVELOPMENT",
		}
	)
}

use std::collections::HashMap;
