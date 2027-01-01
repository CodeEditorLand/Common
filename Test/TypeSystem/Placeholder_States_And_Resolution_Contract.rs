//! # Common::Test::TypeSystem::Placeholder_States_And_Resolution_Contract: typed hole contract
//!
//! ## Contract
//!
//! - `PlaceholderState` is closed: labels round-trip, unknown labels refuse,
//!   default is Reserved, and Resolved/Unresolved/Missing-Or-Stub predicates
//!   partition the states as defined (L7).
//! - Score orders Resolved highest, Missing/Unresolved zero, Stub below
//!   FallbackOnly.
//! - A Placeholder is countable as exactly 1 C and is not a Link.
//! - `Validate` refuses an empty Slot and a Resolved state without a resolution
//!   identity; `Resolve` sets Resolved plus identity; `Mark_Missing` sets
//!   Missing.

use std::collections::BTreeSet;

use Common::Notice::{
	ContainerCount,
	Placeholder,
	PlaceholderFields,
	PlaceholderState,
};

fn Hole(State: PlaceholderState::Enum, Resolution: &str) -> Placeholder {

	Placeholder::From_Body(
		String::from("Placeholder:Member"),

		PlaceholderFields::Struct {
			Slot: String::from("Member"),
			Expected: String::from("Entity"),
			ExpectedContainer: String::from("Container:root"),
			State,
			Resolution: Resolution.to_string(),
			Fallback: String::new(),
			Required: true,
			Cardinality: String::from("1"),
			Constraints: String::new(),
			Origin: Default::default(),
			Provenance: String::from("Test"),
		},
	)
}

#[test]
fn Fn() {

	let mut Labels = BTreeSet::new();

	for State in PlaceholderState::Enum::ALL {
		assert_eq!(
			PlaceholderState::Enum::From_Str(State.As_Str()),

			Some(*State)
		);

		assert!(Labels.insert(State.As_Str()));

		assert_eq!(
			State.Is_Resolved(),

			matches!(State, PlaceholderState::Enum::Resolved)
		);

		assert_eq!(
			State.Is_Unresolved(),

			matches!(
				State,

				PlaceholderState::Enum::Missing
					| PlaceholderState::Enum::Stub
					| PlaceholderState::Enum::Unresolved
					| PlaceholderState::Enum::Deferred
					| PlaceholderState::Enum::FallbackOnly
			)
		);

		assert_eq!(
			State.Is_Missing_Or_Stub(),

			matches!(
				State,

				PlaceholderState::Enum::Missing | PlaceholderState::Enum::Stub
			)
		);
	}

	assert_eq!(PlaceholderState::Enum::From_Str(""), None);

	assert_eq!(PlaceholderState::Enum::From_Str("Unknown"), None);

	assert_eq!(
		PlaceholderState::Enum::default(),

		PlaceholderState::Enum::Reserved
	);

	assert_eq!(PlaceholderState::Enum::Missing.Score(), 0);

	assert_eq!(PlaceholderState::Enum::Unresolved.Score(), 0);

	assert_eq!(PlaceholderState::Enum::Stub.Score(), 25);

	assert_eq!(PlaceholderState::Enum::FallbackOnly.Score(), 60);

	assert_eq!(PlaceholderState::Enum::Resolved.Score(), 100);

	assert!(
		PlaceholderState::Enum::Stub.Score()
			< PlaceholderState::Enum::FallbackOnly.Score()
	);

	let Missing = Hole(PlaceholderState::Enum::Missing, "");

	assert!(Missing.Is_Unresolved());

	assert!(!Missing.Is_Resolved());

	assert!(Missing.Is_Missing_Or_Stub());

	assert_eq!(Missing.Container_Count(), ContainerCount::New(1));

	assert!(Missing.Validate().is_ok());

	let Unresolved = Hole(PlaceholderState::Enum::Unresolved, "");

	assert!(Unresolved.Is_Unresolved());

	assert!(!Unresolved.Is_Missing_Or_Stub());

	assert!(Hole(PlaceholderState::Enum::Resolved, "").Validate().is_err());

	assert!(
		Hole(PlaceholderState::Enum::Resolved, "Entity:resolved")
			.Validate()
			.is_ok()
	);

	let mut Hole_Row = Hole(PlaceholderState::Enum::Missing, "");

	Hole_Row.Resolve("Entity:resolved");

	assert!(Hole_Row.Is_Resolved());

	assert!(!Hole_Row.Is_Unresolved());

	assert_eq!(Hole_Row.Body.Resolution, "Entity:resolved");

	assert_eq!(Hole_Row.Body.State, PlaceholderState::Enum::Resolved);

	assert!(Hole_Row.Validate().is_ok());

	Hole_Row.Mark_Missing();

	assert_eq!(Hole_Row.Body.State, PlaceholderState::Enum::Missing);

	assert!(Hole_Row.Is_Missing_Or_Stub());

	let mut Empty_Slot = Hole(PlaceholderState::Enum::Missing, "");

	Empty_Slot.Body.Slot = String::new();

	assert!(Empty_Slot.Validate().is_err());
}
