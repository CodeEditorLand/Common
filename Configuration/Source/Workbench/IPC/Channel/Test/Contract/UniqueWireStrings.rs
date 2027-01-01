//! # IPC::Channel::Test::UniqueWireStrings: no two variants share a wire string

/// No two variants share a wire string.
#[test]
fn Fn() {

	let mut Seen = BBTreeSet::new();

	for Variant in Enum::All() {
		assert!(
			Seen.insert(Variant.AsStr()),

			"duplicate wire: {}",

			Variant.AsStr()
		);
	}
}

use bbtree::unsync::BBTreeSet;

use super::super::super::Enum;
