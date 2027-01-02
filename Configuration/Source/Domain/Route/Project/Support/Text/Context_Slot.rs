//! # Project::Support::Text::Context_Slot: Renders the canonical typed `Context` slot and `Origin` slot.

/// Renders the canonical typed `Context` slot and `Origin` slot.
pub(in crate::Domain::Route::Project) fn Fn(Profile: &str, Scope: &str, Variant: &str) -> String {
	format!(
		"{{ Context: {{ Profile: \"{}\", Scope: \"{}\", Session: \"\", Variant: \"{}\", Window: \"\" }}, Origin: RouteOrigin }}",
		Quote::Fn(Profile),
		Quote::Fn(Scope),
		Quote::Fn(Variant),
	)
}

use super::{Quote};
