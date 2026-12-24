//! # IPC::Channel::Test::PriorityIsTotal: every variant maps to a priority lane

use super::super::super::Enum;

/// Every variant maps to a priority lane without panicking.
#[test]
fn Fn() {
	// Every variant must match one of three classes; the `_` fallback
	// returning Normal guarantees totality, so this test just runs the
	// mapping on every variant to catch any future match panic.
	for Variant in Enum::All() {
		let _Class = Variant.Priority();
	}
}
