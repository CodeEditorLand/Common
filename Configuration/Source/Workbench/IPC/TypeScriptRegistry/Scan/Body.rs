//! # IPC::TypeScriptRegistry::Scan::Body: the export default body with the as const tail cut

/// The `export default { ... }` body, with the `as const` type tail cut.
pub(super) fn Fn(Source:&str) -> Option<String> {

	let Stripped = super::StripComments::Fn(Source);

	let Start = Stripped.find("export default")?;

	let End = Stripped[Start..]
		.find("as const")
		.map(|Offset| Start + Offset)
		.unwrap_or(Stripped.len());

	Some(Stripped[Start..End].to_string())
}
