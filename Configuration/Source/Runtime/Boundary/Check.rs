//! # Common::Boundary::Check: hard boundary gate

/// Hard boundary gate refusing as `<Name>_boundary refused: <detail>`.
pub mod Named;

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
///
/// # Errors
///
/// Returns the `Report` error or the refusal detail with every count.
pub fn Fn(Root: &Path) -> Result<String, String> {
	Named::Fn(Root, "common", true)
}

use std::path::Path;
