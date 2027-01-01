//! # FileSystem::DTO::Type: filesystem entry type vocabulary
//!
//! ## Contract
//!
//! - `ContractDTOEnum` names the elementary values `Unknown` (0), `File` (1), `Directory`
//!   (2) and `SymbolicLink` (64), matching VS Code's bit values.
//! - `Enum::FromRaw(Value: u8) -> Option<Self>` maps a raw value to its named
//!   variant (mechanism: `match`).
//! - `Bits::Struct` gives the raw `u8` checked meaning, including combined
//!   values such as a symlink to a file (`65`).
//! - Refuses a combined value in `FromRaw`: returns `None` when no named
//!   variant exists (mechanism: `match`).
//! - The flat `Bits::Unknown`, `Bits::File`, `Bits::Directory`,
//!   `Bits::SymbolicLink`, `Bits::Known` and `Bits::Struct` names remain as
//!   aliases for direct callers.
//!
//! ## Limits
//!
//! - Does not validate the numeric wire field `Stat::DTOStat::FileType`; callers
//!   read combined values through `Bits::Struct`.
//!
//! Because: the enum can only name the four elementary values, so the
//! combined bitmask needs its own type rather than a wider enum.

/// The checked file-type bitmask.
pub mod Bits;

/// The named variant for a raw value, when one exists.
mod FromRaw;

/// The type of a filesystem entry.
/// This is a C-like enum with an explicit `u8` representation. The values are
/// chosen to align directly with VS Code's internal `FileType` enum, ensuring
/// seamless interoperability across the IPC boundary. The numeric values are
/// bits, so a real entry may combine them (a symbolic link to a directory);
/// `Bits` carries those combinations, because this enum can only name the four
/// elementary values.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ContractDTOEnum {

	/// The file type is unknown.
	Unknown = 0,

	/// A regular file.
	File = 1,

	/// A directory.
	Directory = 2,

	/// A symbolic link.
	SymbolicLink = 64,
}

use serde::{Deserialize, Serialize};
