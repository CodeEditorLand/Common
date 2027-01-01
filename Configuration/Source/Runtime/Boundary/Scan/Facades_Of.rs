//! # Common::Boundary::Scan::Facades_Of: cross-plane pub use facade scan

/// Cross-plane `pub use` facade lines found in product source, line-numbered.
///
/// A local barrel (`pub use State::*;`, `pub use crate::X;`,
/// `pub use self::X;`, `pub use super::X;`) is not a facade; only a leading
/// `::` or an external crate root in `Rule::FacadeRoots::Const` is.
pub fn Fn(Text:&str) -> Vec<(usize, String)> {

	let mut Out:Vec<(usize, String)> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim_start();

		if Trimmed.starts_with("pub use ")

			&& super::super::Rule::FacadeRoot::Fn(Trimmed).is_some()

		{
			Out.push((Index + 1, Trimmed.to_string()));
		}
	}

	Out
}
