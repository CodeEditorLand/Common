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

pub mod Bits {
	//! # FileSystem::DTO::Type::Bits: the checked file-type bitmask
	//!
	//! ## What this is
	//!
	//! The numeric view of a filesystem entry's type: a `u8` whose low bits are
	//! VS Code's `FileType` values. `File` and `Directory` are mutually exclusive;
	//! `SymbolicLink` is an additive bit, so a link to a file is `65` and a link to
	//! a directory is `66`.
	//!
	//! ## Why it exists
	//!
	//! `DTO::Type::Enum` is a closed enum with four named variants. A symlink to a
	//! file has no variant there, and neither does a symlink to a directory, so the
	//! enum cannot carry a value the native filesystem actually produces. The wire
	//! field `Stat::Struct::FileType` is already a raw `u8`; this type gives that
	//! number checked meaning without renumbering the enum.
	//!
	//! ## What it refuses
	//!
	//! - `File | Directory`: VS Code never produces it, so admitting it would make
	//!   an impossible state representable.
	//! - Any bit outside the known mask: an unknown future bit is preserved in the
	//!   value but is not admissible, and the caller decides whether to refuse.
	//! - `Contains(Unknown)`: zero is not a flag. `Unknown` matches by equality,
	//!   never by a generic subset test that would accept every value.
	//!
	//! Exports: `Struct`.

	use serde::{Deserialize, Serialize};

	use super::Enum;

	/// The `Unknown` value: no type bits set.
	pub const UNKNOWN:u8 = 0;

	/// The `File` bit.
	pub const FILE:u8 = 1;

	/// The `Directory` bit.
	pub const DIRECTORY:u8 = 2;

	/// The `SymbolicLink` bit.
	pub const SYMBOLIC_LINK:u8 = 64;

	/// Every bit this vocabulary knows.
	pub const KNOWN:u8 = FILE | DIRECTORY | SYMBOLIC_LINK;

	/// A checked file-type bitmask, serialised as its numeric value.
	#[derive(
		Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default,
	)]
	#[serde(transparent)]
	pub struct Struct {
		/// The raw bitmask, exactly as it crosses the wire.
		pub Value:u8,
	}

	impl Struct {
		/// Wrap a raw value.
		pub fn New(Value:u8) -> Self { Self { Value } }

		/// The raw value.
		pub fn Raw(&self) -> u8 { self.Value }

		/// Whether every bit of `Flag` is set.
		///
		/// `UNKNOWN` is not a flag: it matches only the value `0`. A generic
		/// subset test would report every value as containing zero, which would
		/// make the one value that means "no type" appear everywhere.
		pub fn Contains(&self, Flag:u8) -> bool {
			match Flag {
				UNKNOWN => self.Value == UNKNOWN,

				_ => self.Value & Flag == Flag,
			}
		}

		/// Whether the entry is a regular file (a link to one counts only through
		/// `IsSymbolicLink`).
		pub fn IsFile(&self) -> bool {
			self.Contains(FILE) && !self.Contains(DIRECTORY)
		}

		/// Whether the entry is a directory.
		pub fn IsDirectory(&self) -> bool {
			self.Contains(DIRECTORY) && !self.Contains(FILE)
		}

		/// Whether the entry is a symbolic link.
		pub fn IsSymbolicLink(&self) -> bool { self.Contains(SYMBOLIC_LINK) }

		/// Whether the value can describe a real filesystem entry.
		///
		/// Admissible: `0`, one of `File`/`Directory`, and either of those with the
		/// `SymbolicLink` bit. Everything else - both base bits, or any unknown
		/// bit - is not a state the native layer produces.
		pub fn IsAdmissible(&self) -> bool {
			if self.Value == UNKNOWN {
				return true;
			}

			if self.Value & !KNOWN != 0 {
				return false;
			}

			match self.Value & !SYMBOLIC_LINK {
				FILE | DIRECTORY => true,

				_ => false,
			}
		}

		/// The closed named variant this value maps to, when it has one.
		pub fn ToEnum(&self) -> Option<Enum> { Enum::FromRaw(self.Value) }
	}

	impl From<u8> for Struct {
		fn from(Value:u8) -> Self { Self { Value } }
	}

	impl From<Struct> for u8 {
		fn from(Value:Struct) -> Self { Value.Value }
	}

	impl From<Enum> for Struct {
		fn from(Value:Enum) -> Self { Self { Value:Value as u8 } }
	}

	#[cfg(test)]
	mod Test {

		use super::{DIRECTORY, FILE, SYMBOLIC_LINK, Struct, UNKNOWN};
		use crate::FileSystem::DTO::Type::Enum;

		#[test]
		fn UnknownMatchesOnlyZero() {
			assert!(Struct::New(UNKNOWN).Contains(UNKNOWN));

			assert!(!Struct::New(FILE).Contains(UNKNOWN));

			assert!(!Struct::New(SYMBOLIC_LINK).Contains(UNKNOWN));
		}

		#[test]
		fn IndividualFlags() {
			let File = Struct::New(FILE);

			assert!(File.IsFile());

			assert!(!File.IsDirectory());

			assert!(!File.IsSymbolicLink());

			let Directory = Struct::New(DIRECTORY);

			assert!(Directory.IsDirectory());

			assert!(!Directory.IsFile());
		}

		/// A link to a file and a link to a directory are real native results the
		/// closed enum cannot name.
		#[test]
		fn LinksAreAdmissible() {
			let LinkToFile = Struct::New(FILE | SYMBOLIC_LINK);

			assert!(LinkToFile.IsAdmissible());

			assert!(LinkToFile.IsSymbolicLink());

			assert!(LinkToFile.IsFile());

			assert_eq!(LinkToFile.ToEnum(), None);

			let LinkToDirectory = Struct::New(DIRECTORY | SYMBOLIC_LINK);

			assert!(LinkToDirectory.IsAdmissible());

			assert!(LinkToDirectory.IsSymbolicLink());

			assert!(LinkToDirectory.IsDirectory());

			assert_eq!(LinkToDirectory.ToEnum(), None);
		}

		/// `File | Directory` is not a filesystem state; admitting it would make an
		/// impossible value representable.
		#[test]
		fn BothBaseBitsAreNotAdmissible() {
			assert!(!Struct::New(FILE | DIRECTORY).IsAdmissible());
		}

		#[test]
		fn UnknownBitsAreNotAdmissible() {
			assert!(!Struct::New(128).IsAdmissible());

			assert!(!Struct::New(FILE | 128).IsAdmissible());

			assert!(!Struct::New(4).IsAdmissible());
		}

		#[test]
		fn KnownValuesMapToTheEnum() {
			assert_eq!(Struct::New(UNKNOWN).ToEnum(), Some(Enum::Unknown));

			assert_eq!(Struct::New(FILE).ToEnum(), Some(Enum::File));

			assert_eq!(Struct::New(DIRECTORY).ToEnum(), Some(Enum::Directory));

			assert_eq!(
				Struct::New(SYMBOLIC_LINK).ToEnum(),
				Some(Enum::SymbolicLink)
			);
		}

		/// The wire value is a number, not a named variant: the field it mirrors is
		/// `Stat::Struct::FileType`, a raw `u8`.
		#[test]
		fn SerdeIsNumeric() {
			let Value = Struct::New(DIRECTORY | SYMBOLIC_LINK);

			let Encoded = serde_json::to_string(&Value).expect("serialise");

			assert_eq!(Encoded, "66");

			let Decoded:Struct = serde_json::from_str("66").expect("deserialise");

			assert_eq!(Decoded, Value);
		}

		#[test]
		fn EnumRoundTrips() {
			for Value in
				[Enum::Unknown, Enum::File, Enum::Directory, Enum::SymbolicLink]
			{
				let Bits = Struct::from(Value);

				assert_eq!(Bits.ToEnum(), Some(Value));

				assert_eq!(u8::from(Bits), Value as u8);
			}
		}
	}
}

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
