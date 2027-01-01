//! # FileSystem::DTO::Type::Bits: the checked file-type bitmask
//!
//! ## Contract
//!
//! - `Record::BitsRecordRow(Value: u8)`: a checked view of VS Code's bit
//!   values; `File` and `Directory` are mutually exclusive and `SymbolicLink`
//!   is additive, so a link to a file is `65` and a link to a directory is
//!   `66`.
//! - `Record::Read::Contains::Fn(&self, Flag: u8) -> bool`: `Unknown` matches
//!   only `0`; any other flag tests that every bit is set (mechanism: `match`).
//! - `Record::Read::IsAdmissible::Fn(&self) -> bool`: admits `0`, `File`,
//!   `Directory` and either base with `SymbolicLink`; refuses both base bits or
//!   any unknown bit (mechanism: `match`).
//! - `MUST NOT` renumber the enum: the wire field `Stat::DTOStat::FileType`
//!   stays a raw `u8`.
//! - The flat `Bits::Struct`, `Bits::Unknown`, `Bits::File`, `Bits::Directory`,
//!   `Bits::SymbolicLink` and `Bits::Known` names remain as aliases for direct
//!   callers.
//!
//! ## Limits
//!
//! - Does not validate on construction: `New` and `From<u8>` accept any `u8`;
//!   callers check `IsAdmissible` when they need a real filesystem state.

/// The `Unknown` value: no type bits set.
pub mod Unknown;

/// The `File` bit.
pub mod File;

/// The `Directory` bit.
pub mod Directory;

/// The `SymbolicLink` bit.
pub mod SymbolicLink;

/// Every bit this vocabulary knows.
pub mod Known;

/// A checked file-type bitmask, serialised as its numeric value.
pub mod Record;

/// The checked bitmask tests.
#[cfg(test)]
mod Test;

pub use Directory::Const as Directory;
pub use File::Const as File;
pub use Known::Const as Known;
pub use Record::BitsRecordRow;
pub use SymbolicLink::Const as SymbolicLink;
pub use Unknown::Const as Unknown;
