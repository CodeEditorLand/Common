//! # Common::Boundary::Scan::Facades_Of: pub use facade scan

/// `pub use` facade lines found in product source, line-numbered.
pub fn Fn(Text:&str) -> Vec<(usize, String)> {

	let mut Out:Vec<(usize, String)> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim_start();

		if Trimmed.starts_with("pub use ") {
			Out.push((Index + 1, Trimmed.to_string()));
		}
	}

	Out
}
