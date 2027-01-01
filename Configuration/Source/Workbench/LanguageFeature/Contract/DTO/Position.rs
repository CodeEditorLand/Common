//! # LanguageFeature::DTO::Position: a zero-based document position
//!
//! ## Contract
//!
//! - `DTOPosition`: serializable zero-based `LineNumber` and `Column` position,
//!   with camelCase wire keys.
//! - `Coordinate::FromUTF16(Line, Column) -> Option<u32>`: convert a UTF-16
//!   code-unit column to a UTF-8 byte column.
//! - `Coordinate::FromUTF8(Line, Column) -> Option<u32>`: convert a UTF-8 byte
//!   column to a UTF-16 code-unit column.
//! - Refuses a column inside a character or past the end of the line with
//!   `None` (mechanism: `Option`/`match`); never clamps.
//! - Refuses a line longer than `u32::MAX` bytes with `None` (mechanism:
//!   `Option`).
//!
//! ## Limits
//!
//! - The caller supplies the line; splitting a document into lines and handling
//!   `\r\n` are outside the column conversion.
//! - Nothing at the struct level: serializable data struct; `Coordinate` owns
//!   the column checks.

/// Checked UTF-16 and UTF-8 column conversion for a supplied line.
pub mod Coordinate {
	//! # LanguageFeature::DTO::Position::Coordinate: columns are not bytes
	//!
	//! ## Contract
	//!
	//! - `FromUTF16(Line, Column) -> Option<u32>`: convert a UTF-16 code-unit
	//!   column to a UTF-8 byte column.
	//! - `FromUTF8(Line, Column) -> Option<u32>`: convert a UTF-8 byte column
	//!   to a UTF-16 code-unit column.
	//! - Refuses a column inside a character or out of range with `None`
	//!   (mechanism: `Option`/`match`); never clamps to the nearest boundary.
	//!
	//! ## Limits
	//!
	//! - The caller supplies the line; splitting a document into lines and
	//!   deciding what to do with `\r\n` are outside this conversion.
	//!
	//! Because: the public `vscode.Position` column counts UTF-16 code units
	//! while a Rust string column counts UTF-8 bytes, and they agree only for
	//! ASCII: for `a😀b` the offset before `b` is byte `5` and unit `3`.

	/// Convert a UTF-16 code-unit column to a UTF-8 byte column.
	///
	/// Returns `None` when the column falls inside a character or past the end
	/// of the line.
	pub fn FromUTF16(Line: &str, Column: u32) -> Option<u32> {
		// The result is a `u32`; a line longer than that cannot be addressed.
		if Line.len() > u32::MAX as usize {
			return None;
		}

		let Target = Column as usize;

		let mut Units = 0usize;

		for (ByteOffset, Character) in Line.char_indices() {
			if Units == Target {
				return Some(ByteOffset as u32);
			}

			if Units > Target {
				// The previous character spans the requested column.
				return None;
			}

			Units += Character.len_utf16();
		}

		match Units == Target {
			true => Some(Line.len() as u32),

			false => None,
		}
	}

	/// Convert a UTF-8 byte column to a UTF-16 code-unit column.
	///
	/// Returns `None` when the column is not a character boundary or is past
	/// the end of the line.
	pub fn FromUTF8(Line: &str, Column: u32) -> Option<u32> {
		// The result is a `u32`; a line longer than that cannot be addressed.
		if Line.len() > u32::MAX as usize {
			return None;
		}

		let Target = Column as usize;

		if Target > Line.len() || !Line.is_char_boundary(Target) {
			return None;
		}

		Some({
			let Eliminated: usize =
				Line[..Target].chars().map(char::len_utf16).sum();

			Eliminated
		} as u32)
	}

	/// Proves column conversion agrees on ASCII and differs around astral
	/// characters, keeps a combining mark boundary, and refuses interior or
	/// out-of-range columns instead of clamping.
	#[cfg(test)]
	mod Test {
		#[test]
		fn ASCIIIsIdentical() {
			for Column in 0..=3 {
				assert_eq!(FromUTF16("abc", Column), Some(Column));

				assert_eq!(FromUTF8("abc", Column), Some(Column));
			}
		}

		/// `a😀b`: bytes `0..6`, UTF-16 units `0..4`. The offset before `b` is
		/// byte `5` and unit `3`.
		#[test]
		fn AstralCharacterDiffers() {
			let Line = "a😀b";

			assert_eq!(FromUTF16(Line, 0), Some(0));

			assert_eq!(FromUTF16(Line, 1), Some(1));

			assert_eq!(FromUTF16(Line, 3), Some(5));

			assert_eq!(FromUTF16(Line, 4), Some(6));

			assert_eq!(FromUTF8(Line, 5), Some(3));

			assert_eq!(FromUTF8(Line, 6), Some(4));
		}

		/// A column inside the surrogate pair, or inside the emoji's bytes, is
		/// not a position: it is refused, never clamped.
		#[test]
		fn InsideACharacterIsRefused() {
			let Line = "a😀b";

			assert_eq!(FromUTF16(Line, 2), None);

			assert_eq!(FromUTF8(Line, 2), None);

			assert_eq!(FromUTF8(Line, 3), None);

			assert_eq!(FromUTF8(Line, 4), None);
		}

		/// A combining mark is its own character: the boundary between `e` and
		/// the mark is a real column.
		#[test]
		fn CombiningMarkHasItsOwnBoundary() {
			let Line = "e\u{0301}x";

			assert_eq!(FromUTF16(Line, 1), Some(1));

			assert_eq!(FromUTF16(Line, 2), Some(3));

			assert_eq!(FromUTF8(Line, 3), Some(2));
		}

		#[test]
		fn EmptyLine() {
			assert_eq!(FromUTF16("", 0), Some(0));

			assert_eq!(FromUTF8("", 0), Some(0));

			assert_eq!(FromUTF16("", 1), None);

			assert_eq!(FromUTF8("", 1), None);
		}

		#[test]
		fn OutOfRangeIsRefused() {
			assert_eq!(FromUTF16("abc", 4), None);

			assert_eq!(FromUTF16("abc", u32::MAX), None);

			assert_eq!(FromUTF8("abc", 4), None);

			assert_eq!(FromUTF8("abc", u32::MAX), None);
		}

		use super::{FromUTF8, FromUTF16};
	}
}

/// A serializable struct representing a position in a text document,
/// consisting of a line number and a column number. This is a fundamental
/// building block for many other DTOs.
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct DTOPosition {
	/// The zero-based line number.
	pub LineNumber: u32,

	/// The zero-based column number.
	pub Column: u32,
}

use serde::{Deserialize, Serialize};
