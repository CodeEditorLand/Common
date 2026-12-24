//! # FileSystem::DTO::Type::Bits::Test::SerdeIsNumeric: the wire value is a number, not a named variant

use super::super::Directory::Const as Directory;
use super::super::Struct;
use super::super::SymbolicLink::Const as SymbolicLink;

/// The wire value is a number, not a named variant: the field it
/// mirrors is `Stat::Struct::FileType`, a raw `u8`.
#[test]
fn Fn() {
	let Value = Struct::New(Directory | SymbolicLink);

	assert_eq!(serde_json::to_string(&Value).expect("serialise"), "66");

	let Decoded:Struct =
		serde_json::from_str("66").expect("deserialise");

	assert_eq!(Decoded, Value);
}
