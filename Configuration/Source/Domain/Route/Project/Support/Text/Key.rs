//! # Project::Support::Text::Key: Renders one TypeScript object key: bare when it is an identifier, quoted

/// Renders one TypeScript object key: bare when it is an identifier, quoted
/// otherwise.
pub(in crate::Domain::Route::Project) fn Fn(Name: &str) -> String {
	let Identifier = !Name.is_empty()
		&& Name
			.chars()
			.next()
			.map(|Each| Each.is_alphabetic() || Each == '_')
			.unwrap_or(false)
		&& Name
			.chars()
			.all(|Each| Each.is_alphanumeric() || Each == '_' || Each == '$');

	if Identifier { String::from(Name) } else { format!("\"{}\"", Quote::Fn(Name)) }
}

use super::{Quote};
