//! # FileSystem::DTO::Type: filesystem entry type vocabulary
//!
//! ## Contract
//!
//! - `Enum` names the elementary values `Unknown` (0), `File` (1),
//!   `Directory` (2) and `SymbolicLink` (64), matching VS Code's bit values.
//! - `Enum::FromRaw(Value: u8) -> Option<Self>` maps a raw value to its named
//!   variant (mechanism: `match`).
//! - `Bits::Struct` gives the raw `u8` checked meaning, including combined
//!   values such as a symlink to a file (`65`).
//! - Refuses a combined value in `FromRaw`: returns `None` when no named
//!   variant exists (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not validate the numeric wire field `Stat::Struct::FileType`;
//!   callers read combined values through `Bits::Struct`.
//!
//! Because: the enum can only name the four elementary values, so the
//! combined bitmask needs its own type rather than a wider enum.

use serde::{Deserialize, Serialize};

pub mod Bits {
	//! # FileSystem::DTO::Type::Bits: the checked file-type bitmask
	//!
	//! ## Contract
	//!
	//! - `Struct(Value: u8)`: a checked view of VS Code's bit values; `File`
	//!   and `Directory` are mutually exclusive and `SymbolicLink` is
	//!   additive, so a link to a file is `65` and a link to a directory is
	//!   `66`.
	//! - `Contains(&self, Flag: u8) -> bool`: `Unknown` matches only `0`; any
	//!   other flag tests that every bit is set (mechanism: `match`).
	//! - `IsAdmissible(&self) -> bool`: admits `0`, `File`, `Directory` and
	//!   either base with `SymbolicLink`; refuses both base bits or any
	//!   unknown bit (mechanism: `match`).
	//! - `MUST NOT` renumber the enum: the wire field `Stat::Struct::FileType`
	//!   stays a raw `u8`.
	//!
	//! ## Limits
	//!
	//! - Does not validate on construction: `New` and `From<u8>` accept any
	//!   `u8`; callers check `IsAdmissible` when they need a real filesystem
	//!   state.

	use serde::{Deserialize, Serialize};

	use super::Enum;

	/// The `Unknown` value: no type bits set.
	pub const Unknown:u8 = 0;

	/// The `File` bit.
	pub const File:u8 = 1;

	/// The `Directory` bit.
	pub const Directory:u8 = 2;

	/// The `SymbolicLink` bit.
	pub const SymbolicLink:u8 = 64;

	/// Every bit this vocabulary knows.
	pub const Known:u8 = File | Directory | SymbolicLink;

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
		/// `Unknown` is not a flag: it matches only the value `0`. A generic
		/// subset test would report every value as containing zero, which would
		/// make the one value that means "no type" appear everywhere.
		pub fn Contains(&self, Flag:u8) -> bool {
			match Flag {
				Unknown => self.Value == Unknown,

				_ => self.Value & Flag == Flag,
			}
		}

		/// Whether the entry is a regular file (a link to one counts only
		/// through `IsSymbolicLink`).
		pub fn IsFile(&self) -> bool {
			self.Contains(File) && !self.Contains(Directory)
		}

		/// Whether the entry is a directory.
		pub fn IsDirectory(&self) -> bool {
			self.Contains(Directory) && !self.Contains(File)
		}

		/// Whether the entry is a symbolic link.
		pub fn IsSymbolicLink(&self) -> bool { self.Contains(SymbolicLink) }

		/// Whether the value can describe a real filesystem entry.
		///
		/// Admissible: `0`, one of `File`/`Directory`, and either of those with
		/// the `SymbolicLink` bit. Everything else - both base bits, or any
		/// unknown bit - is not a state the native layer produces.
		pub fn IsAdmissible(&self) -> bool {
			if self.Value == Unknown {
				return true;
			}

			if self.Value & !Known != 0 {
				return false;
			}

			match self.Value & !SymbolicLink {
				File | Directory => true,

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
		use super::{Directory, File, Struct, SymbolicLink, Unknown};
		use crate::FileSystem::DTO::Type::Enum;

		#[test]
		fn UnknownMatchesOnlyZero() {
			assert!(Struct::New(Unknown).Contains(Unknown));

			assert!(!Struct::New(File).Contains(Unknown));

			assert!(!Struct::New(SymbolicLink).Contains(Unknown));
		}

		/// `Contains` tests every bit for a normal flag.
		#[test]
		fn IndividualFlags() {
			let FileEntry = Struct::New(File);

			assert!(FileEntry.IsFile());

			assert!(!FileEntry.IsDirectory());

			assert!(!FileEntry.IsSymbolicLink());

			let DirectoryEntry = Struct::New(Directory);

			assert!(DirectoryEntry.IsDirectory());

			assert!(!DirectoryEntry.IsFile());
		}

		/// A link to a file and a link to a directory are real native results
		/// the closed enum cannot name.
		#[test]
		fn LinksAreAdmissible() {
			let LinkToFile = Struct::New(File | SymbolicLink);

			assert!(LinkToFile.IsAdmissible());

			assert!(LinkToFile.IsSymbolicLink());

			assert!(LinkToFile.IsFile());

			assert_eq!(LinkToFile.ToEnum(), None);

			let LinkToDirectory = Struct::New(Directory | SymbolicLink);

			assert!(LinkToDirectory.IsAdmissible());

			assert!(LinkToDirectory.IsSymbolicLink());

			assert!(LinkToDirectory.IsDirectory());

			assert_eq!(LinkToDirectory.ToEnum(), None);
		}

		/// `File | Directory` is not a filesystem state; admitting it would
		/// make an impossible value representable.
		#[test]
		fn BothBaseBitsAreNotAdmissible() {
			assert!(!Struct::New(File | Directory).IsAdmissible());
		}

		#[test]
		fn UnknownBitsAreNotAdmissible() {
			assert!(!Struct::New(128).IsAdmissible());

			assert!(!Struct::New(File | 128).IsAdmissible());

			assert!(!Struct::New(4).IsAdmissible());
		}

		/// Each elementary value maps to its named variant.
		#[test]
		fn KnownValuesMapToTheEnum() {
			assert_eq!(Struct::New(Unknown).ToEnum(), Some(Enum::Unknown));

			assert_eq!(Struct::New(File).ToEnum(), Some(Enum::File));

			assert_eq!(Struct::New(Directory).ToEnum(), Some(Enum::Directory));

			assert_eq!(
				Struct::New(SymbolicLink).ToEnum(),
				Some(Enum::SymbolicLink)
			);
		}

		/// The wire value is a number, not a named variant: the field it
		/// mirrors is `Stat::Struct::FileType`, a raw `u8`.
		#[test]
		fn SerdeIsNumeric() {
			let Value = Struct::New(Directory | SymbolicLink);

			let Encoded = serde_json::to_string(&Value).expect("serialise");

			assert_eq!(Encoded, "66");

			let Decoded:Struct =
				serde_json::from_str("66").expect("deserialise");

			assert_eq!(Decoded, Value);
		}

		/// Every enum variant survives a round trip through `Bits::Struct`.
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
