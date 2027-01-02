//! # LanguageFeature::DTO::SemanticTokenLegend: the one canonical semantic-token legend
//!
//! ## Contract
//!
//! - `Const`: the one canonical semantic-token legend table with the 24
//!   token types and 10 token modifiers in exact protocol order, shared by
//!   Mountain Rust metadata and Sky TypeScript bridge consumers.
//! - `TokenTypes` / `TokenModifiers`: ordered name slices projected by every
//!   consumer; no second hand-maintained legend table exists.
//!
//! ## Limits
//!
//! - Data only: provider registration and token normalization stay with
//!   Mountain/Sky; TextMate syntax scopes and lexer keyword tables are
//!   separate facts.

/// One canonical semantic-token legend table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Legend {
	/// Canonical semantic-token type names in protocol order.
	pub TokenTypes: &'static [&'static str],

	/// Canonical semantic-token modifier names in protocol order.
	pub TokenModifiers: &'static [&'static str],
}

/// The one canonical semantic-token legend (24 types, 10 modifiers).
pub const Const: Legend = Legend {
	TokenTypes: &[
		"namespace",
		"type",
		"class",
		"enum",
		"interface",
		"struct",
		"typeParameter",
		"parameter",
		"variable",
		"property",
		"enumMember",
		"decorator",
		"event",
		"function",
		"method",
		"macro",
		"label",
		"comment",
		"string",
		"keyword",
		"number",
		"regexp",
		"operator",
		"member",
	],

	TokenModifiers: &[
		"declaration",
		"definition",
		"readonly",
		"static",
		"deprecated",
		"abstract",
		"async",
		"modification",
		"documentation",
		"defaultLibrary",
	],
};

#[cfg(test)]
mod Tests {
	use super::{Const, Legend};
	use std::collections::BTreeSet;

	#[test]
	fn legend_preserves_canonical_type_and_modifier_order() {
		let Current: Legend = Const;
		assert_eq!(Current.TokenTypes.len(), 24);
		assert_eq!(Current.TokenModifiers.len(), 10);
		assert_eq!(Current.TokenTypes.first(), Some(&"namespace"));
		assert_eq!(Current.TokenTypes.last(), Some(&"member"));
		assert_eq!(Current.TokenModifiers.first(), Some(&"declaration"));
		assert_eq!(Current.TokenModifiers.last(), Some(&"defaultLibrary"));
		assert_eq!(
			Current.TokenTypes.iter().copied().collect::<BTreeSet<_>>().len(),
			24
		);
		assert_eq!(
			Current.TokenModifiers.iter().copied().collect::<BTreeSet<_>>().len(),
			10
		);
	}
}
