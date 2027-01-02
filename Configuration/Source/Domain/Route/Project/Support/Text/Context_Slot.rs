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

/// One typed `{ Context: { Profile, Scope, Session: "", Variant, Window: "" }, Origin: RouteOrigin }` slot value.
pub(in crate::Domain::Route::Project) fn Value(
	Profile: &str,
	Scope: &str,
	Variant: &str,
) -> ModelValueEnum {
	ModelValueEnum::InlineObject(vec![
		(
			String::from("Context"),
			ModelValueEnum::InlineObject(vec![
				(
					String::from("Profile"),
					ModelValueEnum::String(Profile.to_string()),
				),
				(String::from("Scope"), ModelValueEnum::String(Scope.to_string())),
				(String::from("Session"), ModelValueEnum::String(String::new())),
				(
					String::from("Variant"),
					ModelValueEnum::String(Variant.to_string()),
				),
				(String::from("Window"), ModelValueEnum::String(String::new())),
			]),
		),
		(
			String::from("Origin"),
			ModelValueEnum::Reference(String::from("RouteOrigin")),
		),
	])
}

use super::{Quote};

use Syntactic::TypeScript::Model::Value::ModelValueEnum;
