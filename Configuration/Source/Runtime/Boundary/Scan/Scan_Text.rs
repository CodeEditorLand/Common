//! # Common::Boundary::Scan::Scan_Text: forbidden token scan

/// Line-numbered hits of a forbidden token in code lines.
///
/// `//` comments are not facts and are skipped, except inside string and char
/// literals where `//` is ordinary code.
pub fn Fn(Text:&str) -> Vec<(usize, &'static str)> {

	let mut Out = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		if Line.trim_start().starts_with("//") {
			continue;
		}

		let Code = super::Code_Of::Fn(Line);

		for Token in super::super::Rule::ForbiddenTokens::Const {
			if Code.contains(Token) {
				Out.push((Index + 1, Token));
			}
		}
	}

	Out
}
