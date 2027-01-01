//! # FileSystem::DTO::Type::Bits::Test::UnknownBitsAreNotAdmissible: unknown bits are not admissible

#[test]
fn Fn() {

	assert!(!BitsRecordRow::New(128).IsAdmissible());

	assert!(!BitsRecordRow::New(File | 128).IsAdmissible());

	assert!(!BitsRecordRow::New(4).IsAdmissible());
}

use super::super::{File::Const as File, BitsRecordRow};
