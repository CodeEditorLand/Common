//! # FileSystem::DTO::Type::Bits::Record::Read::ToEnum: the closed named variant this value maps to

impl super::super::BitsRecordRow {
	/// The closed named variant this value maps to, when it has one.
	pub fn ToEnum(&self) -> Option<ContractDTOEnum> {
		ContractDTOEnum::FromRaw(self.Value)
	}
}

use crate::FileSystem::DTO::Type::ContractDTOEnum;
