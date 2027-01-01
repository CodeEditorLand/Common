//! # FileSystem::DTO::Type::Bits::Known: every bit this vocabulary knows

/// Every bit this vocabulary knows.
pub const Const: u8 =
	super::File::Const | super::Directory::Const | super::SymbolicLink::Const;
