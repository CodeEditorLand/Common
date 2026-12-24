//! # FileSystem::DTO::Type::Bits::Test::IndividualFlags: Contains tests every bit for a normal flag

/// `Contains` tests every bit for a normal flag.
#[test]
fn Fn() {
	let FileEntry = Struct::New(File);

	assert!(FileEntry.IsFile());

	assert!(!FileEntry.IsDirectory());

	assert!(!FileEntry.IsSymbolicLink());

	let DirectoryEntry = Struct::New(Directory);

	assert!(DirectoryEntry.IsDirectory());

	assert!(!DirectoryEntry.IsFile());
}

use super::super::Directory::Const as Directory;
use super::super::File::Const as File;
use super::super::Struct;
