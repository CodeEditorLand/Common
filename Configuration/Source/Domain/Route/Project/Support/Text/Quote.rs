//! # Project::Support::Text::Quote: Escapes one TypeScript double-quoted string literal body through the shared OXC string emitter

/// Escapes one TypeScript double-quoted string literal body.
///
/// Delegates escaping to the canonical `Syntactic::TypeScript::Emit::String::Fn`
/// (OXC `print_string`) and returns the body between its double quotes; callers
/// keep embedding the body inside their authored `"..."` template text.
pub(in crate::Domain::Route::Project) fn Fn(Text: &str) -> String {
	let Quoted = Syntactic::TypeScript::Emit::String::Fn(Text);

	Quoted
		.strip_prefix('"')
		.and_then(|Each| Each.strip_suffix('"'))
		.unwrap_or(&Quoted)
		.to_string()
}
