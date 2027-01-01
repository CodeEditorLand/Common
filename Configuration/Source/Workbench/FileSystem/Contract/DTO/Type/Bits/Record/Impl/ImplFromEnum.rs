//! # FileSystem::DTO::Type::Bits::Record::Impl::ImplFromEnum: From<Enum> maps the named variant to its bit value

impl From<ContractDTOEnum> for super::super::BitsRecordRow {
	fn from(Value: ContractDTOEnum) -> Self { Self { Value: Value as u8 } }
}

use crate::FileSystem::DTO::Type::ContractDTOEnum;
