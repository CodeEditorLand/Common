//! # FileSystem::DTO::Type::Bits::Test::KnownValuesMapToTheEnum: each elementary value maps to its named variant

/// Each elementary value maps to its named variant.
#[test]
fn Fn() {
	assert_eq!(
		BitsRecordRow::New(Unknown).ToEnum(),
		Some(ContractDTOEnum::Unknown)
	);

	assert_eq!(BitsRecordRow::New(File).ToEnum(), Some(ContractDTOEnum::File));

	assert_eq!(
		BitsRecordRow::New(Directory).ToEnum(),
		Some(ContractDTOEnum::Directory)
	);

	assert_eq!(
		BitsRecordRow::New(SymbolicLink).ToEnum(),
		Some(ContractDTOEnum::SymbolicLink)
	);
}

use super::super::{
	BitsRecordRow,
	Directory::Const as Directory,
	File::Const as File,
	SymbolicLink::Const as SymbolicLink,
	Unknown::Const as Unknown,
};
use crate::FileSystem::DTO::Type::ContractDTOEnum;
