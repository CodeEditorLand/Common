//! # Project::Support::Policy::Policy_Rules_Block: Renders the `PolicyRules` slot table derived from the closed policy set.

/// Renders the `PolicyRules` slot table derived from the closed policy set.
pub(in crate::Domain::Route::Project) fn Fn() -> String {
	let mut Out = String::from("const PolicyRules = {\n");

	for Binding in Policy_Bindings::Fn() {
		let Name = Binding.strip_suffix("Policy").unwrap_or(Binding);

		let _ = write!(
			Out,
			"\t{}: {{ Capability: \"\", Effect: \"\", Guard: \"\", Policy: \"{}\", Reply: \"\", Tier: \"\" }},\n",
			Key::Fn(Name),
			Quote::Fn(Name)
		);
	}

	Out.push_str("} as const;\n\n");

	Out
}

use std::fmt::Write as _;

use super::Policy_Bindings;
use super::super::Text::{Key, Quote};
