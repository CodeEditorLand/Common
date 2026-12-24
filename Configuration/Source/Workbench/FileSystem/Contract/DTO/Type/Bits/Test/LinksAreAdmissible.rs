//! # FileSystem::DTO::Type::Bits::Test::LinksAreAdmissible: a link to a file and a link to a directory are real native results

use super::super::Directory::Const as Directory;
use super::super::File::Const as File;
use super::super::Struct;
use super::super::SymbolicLink::Const as SymbolicLink;

/// A link to a file and a link to a directory are real native results
/// the closed enum cannot name.
#[test]
fn Fn() {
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
