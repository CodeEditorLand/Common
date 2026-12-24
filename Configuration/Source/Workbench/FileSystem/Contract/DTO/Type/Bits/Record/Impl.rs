//! # FileSystem::DTO::Type::Bits::Record::Impl: From conversions

/// `From<u8>` wraps the raw value.
pub mod ImplFromU8;

/// `From<Struct> for u8` unwraps the raw value.
pub mod ImplIntoU8;

/// `From<Enum>` maps the named variant to its bit value.
pub mod ImplFromEnum;
