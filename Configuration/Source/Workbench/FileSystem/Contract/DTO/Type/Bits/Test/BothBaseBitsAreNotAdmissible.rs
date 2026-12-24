//! # FileSystem::DTO::Type::Bits::Test::BothBaseBitsAreNotAdmissible: File | Directory is not a filesystem state

use super::super::Directory::Const as Directory;
use super::super::File::Const as File;
use super::super::Struct;

/// `File | Directory` is not a filesystem state; admitting it would
/// make an impossible value representable.
#[test]
fn Fn() {
	assert!(!Struct::New(File | Directory).IsAdmissible());
}
