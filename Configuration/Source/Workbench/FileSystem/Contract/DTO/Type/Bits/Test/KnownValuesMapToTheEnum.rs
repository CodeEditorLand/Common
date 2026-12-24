//! # FileSystem::DTO::Type::Bits::Test::KnownValuesMapToTheEnum: each elementary value maps to its named variant

use super::super::Directory::Const as Directory;
use super::super::File::Const as File;
use super::super::Struct;
use super::super::SymbolicLink::Const as SymbolicLink;
use super::super::Unknown::Const as Unknown;
use crate::FileSystem::DTO::Type::Enum;

/// Each elementary value maps to its named variant.
#[test]
fn Fn() {
	assert_eq!(Struct::New(Unknown).ToEnum(), Some(Enum::Unknown));

	assert_eq!(Struct::New(File).ToEnum(), Some(Enum::File));

	assert_eq!(Struct::New(Directory).ToEnum(), Some(Enum::Directory));

	assert_eq!(
		Struct::New(SymbolicLink).ToEnum(),
		Some(Enum::SymbolicLink)
	);
}
