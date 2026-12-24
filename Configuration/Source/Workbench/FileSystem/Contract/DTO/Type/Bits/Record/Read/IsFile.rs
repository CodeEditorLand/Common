//! # FileSystem::DTO::Type::Bits::Record::Read::IsFile: whether the entry is a regular file

impl super::super::Struct {
	/// Whether the entry is a regular file (a link to one counts only
	/// through `IsSymbolicLink`).
	pub fn IsFile(&self) -> bool {
		self.Contains(File) && !self.Contains(Directory)
	}
}

use crate::FileSystem::DTO::Type::Bits::Directory::Const as Directory;
use crate::FileSystem::DTO::Type::Bits::File::Const as File;
