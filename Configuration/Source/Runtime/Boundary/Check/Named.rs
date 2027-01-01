//! # Common::Boundary::Check::Named: hard boundary gate refusing as `<Name>_boundary refused: <detail>`

/// Hard boundary gate refusing as `<Name>_boundary refused: <detail>`;
/// `Silent_Scan` runs the silent-null scan when true.
///
/// # Errors
///
/// Returns the `Report::With` error or the refusal detail with every count.
pub fn Fn(
	Root: &Path,

	Name: &str,

	Silent_Scan: bool,
) -> Result<String, String> {
	let Summary = super::super::Report::With::Fn(Root, Silent_Scan)?;

	if Summary.Passed() {
		Ok(Summary.Detail())
	} else {
		Err(format!("{Name}_boundary refused: {}", Summary.Detail()))
	}
}

use std::path::Path;
