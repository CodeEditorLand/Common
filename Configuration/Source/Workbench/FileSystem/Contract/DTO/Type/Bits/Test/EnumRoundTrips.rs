//! # FileSystem::DTO::Type::Bits::Test::EnumRoundTrips: every enum variant survives a round trip through Bits::Struct

/// Every enum variant survives a round trip through `Bits::Struct`.
#[test]
fn Fn() {

	for Value in
		[Enum::Unknown, Enum::File, Enum::Directory, Enum::SymbolicLink]
	{
		let Bits = Struct::from(Value);

		assert_eq!(Bits.ToEnum(), Some(Value));

		assert_eq!(u8::from(Bits), Value as u8);
	}
}

use super::super::Struct;

use crate::FileSystem::DTO::Type::Enum;
