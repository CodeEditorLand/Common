//! # FileSystem::DTO::Type::Bits::Test::UnknownMatchesOnlyZero: Unknown matches only zero

use super::super::File::Const as File;
use super::super::Struct;
use super::super::SymbolicLink::Const as SymbolicLink;
use super::super::Unknown::Const as Unknown;

#[test]
fn Fn() {
	assert!(Struct::New(Unknown).Contains(Unknown));

	assert!(!Struct::New(File).Contains(Unknown));

	assert!(!Struct::New(SymbolicLink).Contains(Unknown));
}
