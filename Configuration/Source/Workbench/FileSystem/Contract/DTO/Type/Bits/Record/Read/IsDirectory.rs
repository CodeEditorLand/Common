//! # FileSystem::DTO::Type::Bits::Record::Read::IsDirectory: whether the entry is a directory

use crate::FileSystem::DTO::Type::Bits::Directory::Const as Directory;
use crate::FileSystem::DTO::Type::Bits::File::Const as File;

impl super::super::Struct {
	/// Whether the entry is a directory.
	pub fn IsDirectory(&self) -> bool {
		self.Contains(Directory) && !self.Contains(File)
	}
}
