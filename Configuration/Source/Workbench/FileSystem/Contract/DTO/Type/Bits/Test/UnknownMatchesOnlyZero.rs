//! # FileSystem::DTO::Type::Bits::Test::UnknownMatchesOnlyZero: Unknown matches only zero

#[test]
fn Fn() {

	assert!(BitsRecordRow::New(Unknown).Contains(Unknown));

	assert!(!BitsRecordRow::New(File).Contains(Unknown));

	assert!(!BitsRecordRow::New(SymbolicLink).Contains(Unknown));
}

use super::super::{
	File::Const as File,
	BitsRecordRow,
	SymbolicLink::Const as SymbolicLink,
	Unknown::Const as Unknown,
};
