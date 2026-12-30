//! # IPC::Channel::Test::RoundTrip: every wire string parses back to its own variant

/// Every wire string parses back to its own variant.
#[test]
fn Fn() {

	for Variant in Enum::All() {
		let Wire = Variant.AsStr();

		assert_eq!(
			*Variant,
			Enum::from_str(Wire).expect("round-trip"),

			"{} failed round-trip",

			Wire
		);
	}
}

use std::str::FromStr;

use super::super::super::Enum;
