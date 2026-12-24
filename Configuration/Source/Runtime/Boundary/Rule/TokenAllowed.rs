//! # Common::Boundary::Rule::TokenAllowed: whether a root-relative file may name one forbidden artifact

/// Whether `File` (root-relative, `/`-separated) may name `Token` because it is
/// the product-owned writer of that artifact.
pub fn Fn(File:&str, Token:&str) -> bool {
	super::TokenExceptions::Const.iter().any(
		|(Allowed_File, Allowed_Token)| {
			*Allowed_File == File && *Allowed_Token == Token
		},
	)
}
