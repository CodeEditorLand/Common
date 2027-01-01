//! # FileSystem::DTO::Type::Bits::Test::EnumRoundTrips: every enum variant survives a round trip through Bits::Struct

/// Every enum variant survives a round trip through `Bits::Struct`.
#[test]
fn Fn() {
	for Value in [
		ContractDTOEnum::Unknown,
		ContractDTOEnum::File,
		ContractDTOEnum::Directory,
		ContractDTOEnum::SymbolicLink,
	] {
		let Bits = BitsRecordRow::from(Value);

		assert_eq!(Bits.ToEnum(), Some(Value));

		assert_eq!(u8::from(Bits), Value as u8);
	}
}

use super::super::BitsRecordRow;
use crate::FileSystem::DTO::Type::ContractDTOEnum;
