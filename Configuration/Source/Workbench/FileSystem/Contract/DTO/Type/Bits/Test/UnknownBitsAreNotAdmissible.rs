//! # FileSystem::DTO::Type::Bits::Test::UnknownBitsAreNotAdmissible: unknown bits are not admissible

#[test]
fn Fn() {
	assert!(!Struct::New(128).IsAdmissible());

	assert!(!Struct::New(File | 128).IsAdmissible());

	assert!(!Struct::New(4).IsAdmissible());
}

use super::super::File::Const as File;
use super::super::Struct;
