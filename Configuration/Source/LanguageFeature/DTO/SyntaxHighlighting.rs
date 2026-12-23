//! # LanguageFeature::DTO::SyntaxHighlighting: full-document syntax highlighting
//!
//! ## Contract
//!
//! - `SyntaxHighlightingTokenFontStyle`: fixed bit values mirroring VS Code's
//!   `SyntaxHighlightingTokenFontStyle` (`None = 0`, `Italic = 1`, `Bold = 2`,
//!   `Underline = 4`, `Strikethrough = 8`); values combine into a bitmask.
//! - `Token`: one dense, offset-free token (`Length`, `Foreground` index into
//!   `Result::ColorMap`, and `FontStyle` bitmask), fields serialised
//!   `camelCase`.
//! - `Struct`: the `languages.computeFullSyntaxHighlighting` result (`Tokens`
//!   plus `ColorMap`), fields serialised `camelCase`.
//! - `MUST NOT` renumber `SyntaxHighlightingTokenFontStyle`: Cocoon reads the
//!   values as a wire contract (mechanism: fixed assignments).
//!
//! ## Limits
//!
//! - Does not compute tokens or resolve the active theme: the host owns the
//!   TextMate grammars and the colour map.

use serde::{Deserialize, Serialize};

/// The font style bits of one syntax-highlighting token.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SyntaxHighlightingTokenFontStyle {
	/// No font style.
	None = 0,

	/// Italic text.
	Italic = 1,

	/// Bold text.
	Bold = 2,

	/// Underlined text.
	Underline = 4,

	/// Strikethrough text.
	Strikethrough = 8,
}

/// One colored run of characters.
#[derive(
	Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq,
)]
#[serde(rename_all = "camelCase")]
pub struct Token {
	/// The number of characters the token spans.
	pub Length:u32,

	/// The index into `Struct::ColorMap` selecting this run's foreground.
	pub Foreground:u32,

	/// The font style bitmask (see `SyntaxHighlightingTokenFontStyle`).
	pub FontStyle:u8,
}

/// The result of `languages.computeFullSyntaxHighlighting`.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The tokens covering the input exactly and back to back.
	pub Tokens:Vec<Token>,

	/// Maps a token foreground index to a CSS colour string.
	pub ColorMap:Vec<String>,
}
