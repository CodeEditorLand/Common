//! # FileSystem::DTO::Type::Bits::Test::UnknownMatchesOnlyZero: Unknown matches only zero

#[test]
fn Fn() {

	assert!(Struct::New(Unknown).Contains(Unknown));

	assert!(!Struct::New(File).Contains(Unknown));

	assert!(!Struct::New(SymbolicLink).Contains(Unknown));
}

use super::super::{
	File::Const as File,
	Struct,
	SymbolicLink::Const as SymbolicLink,
	Unknown::Const as Unknown,
};
