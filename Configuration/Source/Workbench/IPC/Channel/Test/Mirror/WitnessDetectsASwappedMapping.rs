//! # IPC::Channel::Test::WitnessDetectsASwappedMapping: a swapped mapping keeps set equality and must still fail

/// A swapped mapping keeps set equality and must still fail.
#[test]
fn Fn() {
	let Fixture = include_str!("../Swapped.ts");

	let Expected = vec![
		("A".to_string(), "wire:a".to_string()),
		("B".to_string(), "wire:b".to_string()),
	];

	match CompareSource(Fixture, &Expected) {
		Outcome::Drift(Drift) => {
			assert!(Drift.OnlyInRust.is_empty());

			assert!(Drift.OnlyInTypeScript.is_empty());

			assert_eq!(Drift.Mismatched.len(), 2);
		},

		Other => panic!("expected name-level drift, got {Other:?}"),
	}

	// The aliased comparison must see the same defect when no alias is
	// declared: a swap keeps the set of wires identical.
	match CompareAliasedSource(Fixture, &Expected, &[]) {
		Outcome::Drift(Drift) => {
			assert_eq!(Drift.Mismatched.len(), 2);
		},

		Other => panic!("expected aliased drift, got {Other:?}"),
	}
}

use crate::IPC::TypeScriptRegistry::Compare::AliasedSource::Fn as CompareAliasedSource;
use crate::IPC::TypeScriptRegistry::Compare::Outcome::Enum as Outcome;
use crate::IPC::TypeScriptRegistry::Compare::Source::Fn as CompareSource;
