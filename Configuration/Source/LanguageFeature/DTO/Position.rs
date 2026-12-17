//! # PositionDTO
//!
//! ## What this is
//!
//! A serializable zero-based line and column position in a text document,
//! with the `Coordinate` child for checked column conversion.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct; the `Coordinate`
//!   conversion owns range checks.

use serde::{Deserialize, Serialize};

pub mod Coordinate {

	//! # LanguageFeature::DTO::Position::Coordinate: columns are not bytes
	//!
	//! ## What this is
	//!
	//! The checked conversion between the two column encodings that meet at a
	//! language-feature boundary:
	//!
	//! - the public `vscode.Position` column, counted in UTF-16 code units;
	//! - a Rust string column, counted in UTF-8 bytes.
	//!
	//! ## Why it exists
	//!
	//! They agree only for ASCII. For the line `a😀b` the offset before `b` is
	//! UTF-8 byte `5` and UTF-16 unit `3`. A consumer that slices a Rust string
	//! with a UTF-16 column either panics on a non-boundary or silently reads
	//! the wrong character, and the emoji occupies two UTF-16 units, so one
	//! column value names a position *inside* a character.
	//!
	//! ## What it refuses
	//!
	//! - A column inside a character: a UTF-16 column of `2` in `a😀b` splits
	//!   the surrogate pair, and a UTF-8 column of `2` splits the emoji's
	//!   bytes. Both return `None` rather than clamping to the nearest
	//!   boundary.
	//! - An out-of-range column.
	//!
	//! The caller supplies the line: splitting a document into lines (and
	//! deciding what to do with `\r\n`) is a separate step, not a column
	//! conversion.
	//!
	//! Exports: `FromUtf16`, `FromUtf8`.

	/// Convert a UTF-16 code-unit column to a UTF-8 byte column.
	///
	/// Returns `None` when the column falls inside a character or past the end
	/// of the line.
	pub fn FromUtf16(Line:&str, Column:u32) -> Option<u32> {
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
	pub fn FromUtf8(Line:&str, Column:u32) -> Option<u32> {
		// The result is a `u32`; a line longer than that cannot be addressed.
		if Line.len() > u32::MAX as usize {
			return None;
		}

		let Target = Column as usize;

		if Target > Line.len() || !Line.is_char_boundary(Target) {
			return None;
		}

		let Units:usize = Line[..Target].chars().map(char::len_utf16).sum();

		Some(Units as u32)
	}

	#[cfg(test)]
	mod Test {

		use super::{FromUtf8, FromUtf16};

		#[test]
		fn ASCIIIsIdentical() {
			for Column in 0..=3 {
				assert_eq!(FromUtf16("abc", Column), Some(Column));

				assert_eq!(FromUtf8("abc", Column), Some(Column));
			}
		}

		/// `a😀b`: bytes `0..6`, UTF-16 units `0..4`. The offset before `b` is
		/// byte `5` and unit `3`.
		#[test]
		fn AstralCharacterDiffers() {
			let Line = "a😀b";

			assert_eq!(FromUtf16(Line, 0), Some(0));

			assert_eq!(FromUtf16(Line, 1), Some(1));

			assert_eq!(FromUtf16(Line, 3), Some(5));

			assert_eq!(FromUtf16(Line, 4), Some(6));

			assert_eq!(FromUtf8(Line, 5), Some(3));

			assert_eq!(FromUtf8(Line, 6), Some(4));
		}

		/// A column inside the surrogate pair, or inside the emoji's bytes, is
		/// not a position: it is refused, never clamped.
		#[test]
		fn InsideACharacterIsRefused() {
			let Line = "a😀b";

			assert_eq!(FromUtf16(Line, 2), None);

			assert_eq!(FromUtf8(Line, 2), None);

			assert_eq!(FromUtf8(Line, 3), None);

			assert_eq!(FromUtf8(Line, 4), None);
		}

		/// A combining mark is its own character: the boundary between `e` and
		/// the mark is a real column.
		#[test]
		fn CombiningMarkHasItsOwnBoundary() {
			let Line = "e\u{0301}x";

			assert_eq!(FromUtf16(Line, 1), Some(1));

			assert_eq!(FromUtf16(Line, 2), Some(3));

			assert_eq!(FromUtf8(Line, 3), Some(2));
		}

		#[test]
		fn EmptyLine() {
			assert_eq!(FromUtf16("", 0), Some(0));

			assert_eq!(FromUtf8("", 0), Some(0));

			assert_eq!(FromUtf16("", 1), None);

			assert_eq!(FromUtf8("", 1), None);
		}

		#[test]
		fn OutOfRangeIsRefused() {
			assert_eq!(FromUtf16("abc", 4), None);

			assert_eq!(FromUtf16("abc", u32::MAX), None);

			assert_eq!(FromUtf8("abc", 4), None);

			assert_eq!(FromUtf8("abc", u32::MAX), None);
		}
	}
}

/// A serializable struct representing a position in a text document,

/// consisting of a line number and a column number. This is a fundamental
/// building block for many other DTOs.
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The zero-based line number.
	pub LineNumber:u32,

	/// The zero-based column number.
	pub Column:u32,
}
