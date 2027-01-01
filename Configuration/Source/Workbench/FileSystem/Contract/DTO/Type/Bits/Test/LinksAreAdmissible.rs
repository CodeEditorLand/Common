//! # FileSystem::DTO::Type::Bits::Test::LinksAreAdmissible: a link to a file and a link to a directory are real native results

/// A link to a file and a link to a directory are real native results
/// the closed enum cannot name.
#[test]
fn Fn() {

	let LinkToFile = BitsRecordRow::New(File | SymbolicLink);

	assert!(LinkToFile.IsAdmissible());

	assert!(LinkToFile.IsSymbolicLink());

	assert!(LinkToFile.IsFile());

	assert_eq!(LinkToFile.ToEnum(), None);

	let LinkToDirectory = BitsRecordRow::New(Directory | SymbolicLink);

	assert!(LinkToDirectory.IsAdmissible());

	assert!(LinkToDirectory.IsSymbolicLink());

	assert!(LinkToDirectory.IsDirectory());

	assert_eq!(LinkToDirectory.ToEnum(), None);
}

use super::super::{
	Directory::Const as Directory,
	File::Const as File,
	BitsRecordRow,
	SymbolicLink::Const as SymbolicLink,
};
