//! # FileSystem::DTO::Type::Bits::Record::Impl::ImplFromEnum: From<Enum> maps the named variant to its bit value

use crate::FileSystem::DTO::Type::Enum;

impl From<Enum> for super::super::Struct {
	fn from(Value:Enum) -> Self { Self { Value:Value as u8 } }
}
