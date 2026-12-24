//! # FileSystem::DTO::Type::Bits::Record::Read::IsAdmissible: whether the value can describe a real filesystem entry

use crate::FileSystem::DTO::Type::Bits::Directory::Const as Directory;
use crate::FileSystem::DTO::Type::Bits::File::Const as File;
use crate::FileSystem::DTO::Type::Bits::Known::Const as Known;
use crate::FileSystem::DTO::Type::Bits::SymbolicLink::Const as SymbolicLink;
use crate::FileSystem::DTO::Type::Bits::Unknown::Const as Unknown;

impl super::super::Struct {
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
}
