//! # Project::Support::Text::Quote: Escapes one TypeScript double-quoted string literal body.

/// Escapes one TypeScript double-quoted string literal body.
pub(in crate::Domain::Route::Project) fn Fn(Text: &str) -> String {
	let mut Out = String::new();

	for Character in Text.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Each => Out.push(Each),
		}
	}

	Out
}
