//! # FileTypeDTO
//!
//! ## What this is
//!
//! The elementary file type enum (`Unknown`=0, `File`=1, `Directory`=2,
//! `SymbolicLink`=64) matching VS Code's bit values, plus the `Bits` child for
//! combined bitmask values (e.g. symlink to file `65`).
//!
//! ## What it refuses
//!
//! - A combined value: `FromRaw` returns `None` for values without a named
//!   variant; callers read those through `Bits`.

use serde::{Deserialize, Serialize};

/// The numeric bitmask view of a file type.
///
/// A symlink to a file (`65`) and a symlink to a directory (`66`) are real
/// native results with no variant here; `Bits` carries them.
pub mod Bits;

/// The type of a filesystem entry.
/// This is a C-like enum with an explicit `u8` representation. The values are
/// chosen to align directly with VS Code's internal `FileType` enum, ensuring
/// seamless interoperability across the IPC boundary. The numeric values are
/// bits, so a real entry may combine them (a symbolic link to a directory);
/// `Bits` carries those combinations, because this enum can only name the four
/// elementary values.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Enum {
	/// The file type is unknown.
	Unknown = 0,

	/// A regular file.
	File = 1,

	/// A directory.
	Directory = 2,

	/// A symbolic link.
	SymbolicLink = 64,
}

impl Enum {
	/// The named variant for a raw value, when one exists.
	///
	/// A combined value (`65`, `66`) has no named variant; the caller reads it
	/// through `Bits` instead.
	pub fn FromRaw(Value:u8) -> Option<Self> {
		match Value {
			0 => Some(Self::Unknown),

			1 => Some(Self::File),

			2 => Some(Self::Directory),

			64 => Some(Self::SymbolicLink),

			_ => None,
		}
	}
}
