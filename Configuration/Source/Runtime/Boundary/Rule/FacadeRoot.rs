//! # Common::Boundary::Rule::FacadeRoot: external crate root of a cross-plane pub use line

/// Returns the external crate root of a cross-plane `pub use` line, or `None`
/// for a local barrel (`pub use State::*;`, `pub use crate::X;`,
/// `pub use self::X;`, `pub use super::X;`) or a non-`pub use` line.
///
/// The line is parsed with `syn` as one `use` item; a reported first line of a
/// multi-line grouped `pub use` (`pub use Hosted::X::{`) is closed as an empty
/// group before parsing so it still names the same external root.
pub fn Fn(Line: &str) -> Option<String> {
	let Trimmed = Line.trim();

	let Normalized = match Trimmed.strip_suffix('{') {
		Some(Head) => format!("{Head}{{}};"),

		None if Trimmed.ends_with(';') => Trimmed.to_string(),

		None => format!("{Trimmed};"),
	};

	let Item = syn::parse_str::<syn::ItemUse>(&Normalized).ok()?;

	if !matches!(&Item.vis, syn::Visibility::Public(_)) {
		return None;
	}

	let First = First_Ident(&Item.tree)?.to_string();

	if Item.leading_colon.is_some() {
		return Is_Root(&First).then_some(First);
	}

	let Known = super::FacadeRoots::Const.contains(&First.as_str());

	Known.then_some(First)
}

fn First_Ident(Tree: &syn::UseTree) -> Option<&syn::Ident> {
	match Tree {
		syn::UseTree::Path(Path) => Some(&Path.ident),

		syn::UseTree::Name(Name) => Some(&Name.ident),

		syn::UseTree::Rename(Rename) => Some(&Rename.ident),

		syn::UseTree::Glob(_) | syn::UseTree::Group(_) => None,
	}
}

fn Is_Root(Root: &str) -> bool {
	!Root.is_empty()
		&& Root.chars().all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
}
