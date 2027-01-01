//! # LanguageFeature::DTO::SyntaxHighlighting: full-document syntax highlighting
//!
//! ## Contract
//!
//! - `SyntaxHighlightingTokenFontStyle::SyntaxHighlightingSyntaxHighlightingTokenFontStyle`: fixed bit values mirroring VS
//!   Code's `SyntaxHighlightingTokenFontStyle` (`None = 0`, `Italic = 1`, `Bold
//!   = 2`, `Underline = 4`, `Strikethrough = 8`); values combine into a
//!   bitmask.
//! - `Token::SyntaxHighlightingToken`: one dense, offset-free token (`Length`,
//!   `Foreground` index into `Result::ColorMap`, and `FontStyle` bitmask),
//!   fields serialised `camelCase`.
//! - `DTOSyntaxHighlighting`: the `languages.computeFullSyntaxHighlighting`
//!   result (`Tokens` plus `ColorMap`), fields serialised `camelCase`.
//! - `MUST NOT` renumber `SyntaxHighlightingTokenFontStyle::SyntaxHighlightingSyntaxHighlightingTokenFontStyle`: Cocoon reads
//!   the values as a wire contract (mechanism: fixed assignments).
//!
//! ## Limits
//!
//! - Does not compute tokens or resolve the active theme: the host owns the
//!   TextMate grammars and the colour map.

/// The font style bits of one syntax-highlighting token.
#[path = "SyntaxHighlighting/SyntaxHighlightingTokenFontStyle.rs"]
pub mod SyntaxHighlightingTokenFontStyle;

/// One colored run of characters.
#[path = "SyntaxHighlighting/Token.rs"]
pub mod Token;

/// The result of `languages.computeFullSyntaxHighlighting`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DTOSyntaxHighlighting {
	/// The tokens covering the input exactly and back to back.
	pub Tokens: Vec<Token::SyntaxHighlightingToken>,

	/// Maps a token foreground index to a CSS colour string.
	pub ColorMap: Vec<String>,
}

use serde::{Deserialize, Serialize};
