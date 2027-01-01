//! # Bundle::ResourceKey: the Tauri resource key of one source address
//!
//! ## Contract
//!
//! - `Fn(From) -> String`: the key relative to `Element/Mountain` (where
//!   `tauri.conf.json` lives): an `Element/Mountain/` prefix is stripped, any
//!   other `Element/` prefix becomes `../<rest>`, and anything else is kept.

/// The Tauri resource key of a repo-relative source address (relative to
/// `Element/Mountain`, where `tauri.conf.json` lives).
pub fn Fn(From: &str) -> String {
	match From.strip_prefix("Element/Mountain/") {
		Some(Rest) => Rest.to_string(),

		None => {
			match From.strip_prefix("Element/") {
				Some(Rest) => format!("../{Rest}"),

				None => From.to_string(),
			}
		},
	}
}
