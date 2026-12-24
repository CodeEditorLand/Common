//! # IPC::Channel::Test::UniqueWireStrings: no two variants share a wire string

use super::super::super::Enum;

/// No two variants share a wire string.
#[test]
fn Fn() {
	let mut Seen = std::collections::HashSet::new();

	for Variant in Enum::All() {
		assert!(
			Seen.insert(Variant.AsStr()),
			"duplicate wire: {}",
			Variant.AsStr()
		);
	}
}
