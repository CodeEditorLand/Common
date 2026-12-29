//! # Common::Boundary::Rule::FacadeAllowed: whether a root-relative file may re-export one external crate root

/// Whether `File` (root-relative, `/`-separated) may re-export `Root` because it
/// is an explicitly allowlisted legitimate cross-crate re-export.
pub fn Fn(File:&str, Root:&str) -> bool {
	super::FacadeExceptions::Const.iter().any(
		|(Allowed_File, Allowed_Root)| {
			*Allowed_File == File && *Allowed_Root == Root
		},
	)
}
