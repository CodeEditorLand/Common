//! # Common::Boundary::Scan::Facades_Of: cross-plane pub use facade scan
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, String)>`: cross-plane `pub use` facade lines
//!   found in product source, line-numbered. The source is parsed with `syn`;
//!   every public `use` item (including items inside inline modules) is
//!   classified by `Rule::FacadeRoot::Fn` on its trimmed source line. A local
//!   barrel (`pub use State::*;`, `pub use crate::X;`, `pub use self::X;`,
//!   `pub use super::X;`) is not a facade; only a leading `::` or an external
//!   crate root in `Rule::FacadeRoots::Const` is.
//!
//! ## Limits
//!
//! - Source that does not parse as a Rust file yields no facade rows; the
//!   compiler rejects malformed source anyway. A line carrying two public
//!   `use` items is reported once, at its first item.

/// Cross-plane `pub use` facade lines found in product source, line-numbered.
pub fn Fn(Text: &str) -> Vec<(usize, String)> {
	let Ok(File) = syn::parse_file(Text) else {
		return Vec::new();
	};

	let mut Collector = Uses { Lines: Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, &File);

	let Source_Lines: Vec<&str> = Text.lines().collect();

	let mut Out: Vec<(usize, String)> = Vec::new();

	for Line in Collector.Lines {
		let Some(Index) = Line.checked_sub(1) else {
			continue;
		};

		let Some(Source) = Source_Lines.get(Index) else {
			continue;
		};

		let Trimmed = Source.trim_start();

		if super::super::Rule::FacadeRoot::Fn(Trimmed).is_none() {
			continue;
		}

		if Out.iter().any(|(Seen, _)| *Seen == Line) {
			continue;
		}

		Out.push((Line, Trimmed.to_string()));
	}

	Out
}

/// Public `use` items in a parsed Rust source.
struct Uses {
	Lines: Vec<usize>,
}

impl<'ast> syn::visit::Visit<'ast> for Uses {
	fn visit_item_use(&mut self, Node: &'ast syn::ItemUse) {
		if matches!(&Node.vis, syn::Visibility::Public(_)) {
			self.Lines.push(Node.use_token.span.start().line);
		}
	}
}
