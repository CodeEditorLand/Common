//! # FileSystem::DTO::Type::Bits::Record::Read::ToEnum: the closed named variant this value maps to

impl super::super::Struct {

	/// The closed named variant this value maps to, when it has one.
	pub fn ToEnum(&self) -> Option<Enum> { Enum::FromRaw(self.Value) }
}

use crate::FileSystem::DTO::Type::Enum;
