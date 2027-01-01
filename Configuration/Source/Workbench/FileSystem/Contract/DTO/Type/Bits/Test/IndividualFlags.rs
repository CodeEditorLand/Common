//! # FileSystem::DTO::Type::Bits::Test::IndividualFlags: Contains tests every bit for a normal flag

/// `Contains` tests every bit for a normal flag.
#[test]
fn Fn() {

	let FileEntry = BitsRecordRow::New(File);

	assert!(FileEntry.IsFile());

	assert!(!FileEntry.IsDirectory());

	assert!(!FileEntry.IsSymbolicLink());

	let DirectoryEntry = BitsRecordRow::New(Directory);

	assert!(DirectoryEntry.IsDirectory());

	assert!(!DirectoryEntry.IsFile());
}

use super::super::{
	Directory::Const as Directory,
	File::Const as File,
	BitsRecordRow,
};
