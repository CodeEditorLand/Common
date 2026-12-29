//! # Common::Boundary::Rule::FacadeRoot: external crate root of a cross-plane pub use line

/// Returns the external crate root of a cross-plane `pub use` line, or `None`
/// for a local barrel (`pub use State::*;`, `pub use crate::X;`,
/// `pub use self::X;`, `pub use super::X;`) or a non-`pub use` line.
///
/// A leading `::` marks any external crate; a bare root marks only a crate in
/// `FacadeRoots::Const`.
pub fn Fn(Line:&str) -> Option<String> {
	let Trimmed = Line.trim_start();

	let Rest = Trimmed.strip_prefix("pub use ")?.trim_start();

	if let Some(External) = Rest.strip_prefix("::") {
		let Root = External.split("::").next().unwrap_or("").trim();

		return Is_Root(Root).then(|| Root.to_string());
	}

	let Root = Rest.split("::").next().unwrap_or("").trim();

	super::FacadeRoots::Const
		.contains(&Root)
		.then(|| Root.to_string())
}

fn Is_Root(Root:&str) -> bool {
	!Root.is_empty()
		&& Root
			.chars()
			.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
}
