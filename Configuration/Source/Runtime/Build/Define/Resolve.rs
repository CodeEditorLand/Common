//! # Build::Define::Resolve: Resolve every row of `Table` for one environment

/// Resolve every row of `Table::Const` for one environment.
///
/// Each returned literal is the JavaScript source the bundler substitutes:
/// `true`/`false` for `Dev`, a quoted string for `Build` and `Env`.
pub fn Fn(Env:&HashMap<String, String>) -> Vec<(String, String)> {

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

				"Build" => format!("{:?}", Increment::Resolve::Fn(Env)),

				"Env" => {
					format!(
						"{:?}",

						Env.get(*EnvName)
							.cloned()
							.unwrap_or_else(|| (*Default).to_string())
					)
				},

				_ => continue,
			},
		));
	}

	Out
}

use std::collections::HashMap;

use crate::Build::{Dev, Increment};
