//! # FileSystem::DTO::Type::Bits::Test::SerdeIsNumeric: the wire value is a number, not a named variant

/// The wire value is a number, not a named variant: the field it
/// mirrors is `Stat::DTOStat::FileType`, a raw `u8`.
#[test]
fn Fn() {
	let Value = BitsRecordRow::New(Directory | SymbolicLink);

	assert_eq!(serde_json::to_string(&Value).expect("serialise"), "66");

	let Decoded: BitsRecordRow =
		serde_json::from_str("66").expect("deserialise");

	assert_eq!(Decoded, Value);
}

use super::super::{
	BitsRecordRow,
	Directory::Const as Directory,
	SymbolicLink::Const as SymbolicLink,
};
