//! # FileSystem::DTO::Type::Bits::Record::Read::IsSymbolicLink: whether the entry is a symbolic link

impl super::super::BitsRecordRow {

	/// Whether the entry is a symbolic link.
	pub fn IsSymbolicLink(&self) -> bool { self.Contains(SymbolicLink) }
}

use crate::FileSystem::DTO::Type::Bits::SymbolicLink::Const as SymbolicLink;
