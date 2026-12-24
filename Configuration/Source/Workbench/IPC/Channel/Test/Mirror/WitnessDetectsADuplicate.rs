//! # IPC::Channel::Test::WitnessDetectsADuplicate: a duplicate property is a mismatch

/// A duplicate property on either side is a mismatch, not a silent win for
/// whichever occurrence is read last.
#[test]
fn Fn() {
	let Expected = vec![("A".to_string(), "wire:a".to_string())];

	match CompareSource(
		include_str!("../Duplicate.ts"),
		&Expected,
	) {
		Outcome::Drift(Drift) => {
			assert_eq!(Drift.Mismatched.len(), 1);

			assert_eq!(Drift.Mismatched[0].0, "A");
		},

		Other => panic!("expected drift, got {Other:?}"),
	}
}

use crate::IPC::TypeScriptRegistry::Compare::Outcome::Enum as Outcome;
use crate::IPC::TypeScriptRegistry::Compare::Source::Fn as CompareSource;
