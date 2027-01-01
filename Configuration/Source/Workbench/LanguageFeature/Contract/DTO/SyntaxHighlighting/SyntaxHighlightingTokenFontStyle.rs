//! # LanguageFeature::DTO::SyntaxHighlighting::SyntaxHighlightingTokenFontStyle: font style bits of a token
//!
//! ## Contract
//!
//! - `SyntaxHighlightingSyntaxHighlightingTokenFontStyle`: fixed bit values
//!   mirroring VS Code's `SyntaxHighlightingTokenFontStyle` (`None = 0`,
//!   `Italic = 1`, `Bold = 2`, `Underline = 4`, `Strikethrough = 8`); values
//!   combine into a bitmask.
//! - `MUST NOT` renumber the values: Cocoon reads them as a wire contract
//!   (mechanism: fixed assignments).

/// The font style bits of one syntax-highlighting token.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum SyntaxHighlightingSyntaxHighlightingTokenFontStyle {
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

use serde::{Deserialize, Serialize};
