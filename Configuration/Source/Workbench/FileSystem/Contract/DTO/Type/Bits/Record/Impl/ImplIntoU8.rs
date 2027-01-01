//! # FileSystem::DTO::Type::Bits::Record::Impl::ImplIntoU8: From<Struct> for u8 unwraps the raw value

impl From<super::super::BitsRecordRow> for u8 {
	fn from(Value: super::super::BitsRecordRow) -> Self { Value.Value }
}
