//! # LanguageFeature::DTO::SyntaxHighlighting::Token: one colored run of characters
//!
//! ## Contract
//!
//! - `SyntaxHighlightingToken`: one dense, offset-free token (`Length`,
//!   `Foreground` index into the result's `ColorMap`, and `FontStyle` bitmask),
//!   fields serialised `camelCase`.

/// One colored run of characters.
#[derive(
	Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq,
)]
#[serde(rename_all = "camelCase")]
pub struct SyntaxHighlightingToken {
	/// The number of characters the token spans.
	pub Length: u32,

	/// The index into `Struct::ColorMap` selecting this run's foreground.
	pub Foreground: u32,

	/// The font style bitmask (see `SyntaxHighlightingTokenFontStyle`).
	pub FontStyle: u8,
}

use serde::{Deserialize, Serialize};
