//! # FileSystem::DTO::Type::Bits::Record::Impl::ImplFromU8: From<u8> wraps the raw value

impl From<u8> for super::super::BitsRecordRow {

	fn from(Value:u8) -> Self { Self { Value } }
}
