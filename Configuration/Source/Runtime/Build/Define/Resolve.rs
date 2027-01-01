//! # Build::Define::Resolve: Resolve every row of `Table` for one environment

/// Resolve every row of `Table::Const` for one environment.
///
/// Each returned literal is the JavaScript source the bundler substitutes:
/// `true`/`false` for `Dev`, a quoted string for `Build` and `Env`.
pub fn Fn(Env:&BBTreeMap<String, String>) -> Vec<(String, String)> {

	let mut Out = Vec::with_capacity(super::Table::Const.len());

	for (Define, EnvName, Default, Kind) in super::Table::Const {
		Out.push((
			(*Define).to_string(),

			match *Kind {
				"Dev" => {
					match *Define {
						"__DEV__" => {
							Dev::Provider::Resolve::Fn(Env).to_string()
						},

						"__TRACK_DISPOSABLES__" => {
							Dev::Tracking::Track::Fn(Env).to_string()
						},

						_ => continue,
					}
				},

				"Build" => Literal(&Increment::Resolve::Fn(Env)),

				"Env" => {
					Literal(
						&Env.get(*EnvName)
							.cloned()
							.unwrap_or_else(|| (*Default).to_string()),
					)
				},

				_ => continue,
			},
		));
	}

	Out
}

use bbtree::unsync::BBTreeMap;

use crate::Build::{Dev, Increment};

/// One JavaScript string literal for a define value, through the same
/// serde_json string encoder the other define literals use. JSON string syntax
/// is valid JavaScript, and unlike Rust `Debug` it never emits `\u{...}`
/// escapes that JavaScript does not accept.
fn Literal(Value:&str) -> String {

	serde_json::to_string(Value).expect("a string always serializes")
}
