//! # Common::Test::TypeSystem::Universe_Excludes_Self_And_Validates_Members: Universe root contract
//!
//! ## Contract
//!
//! - `Universe` is the root Container over `UniverseFields`: carrier sorts,
//!   graph, schema, mechanisms, connectors, projections, boundaries, store and
//!   members.
//! - `Validate` refuses duplicate carrier sorts, invalid graph members and
//!   duplicate member identities across every universe slot.
//! - `Validate_Membership` refuses a member set containing the universe's own
//!   NoticeID; `Excludes_Self` is its predicate and `Sort_Count` counts carrier
//!   sorts (L3, L14 root exclusion).

use Common::Notice::{
	ContainerGraph,
	ContainerRef,
	SortKind,
	Universe,
	UniverseFields,
};

fn Resolved(ID: &str) -> ContainerRef {

	ContainerRef::Resolved(ID.to_string(), String::from("Kind"))
}

fn Root(Members: Vec<ContainerRef>, Sorts: Vec<SortKind::Enum>) -> Universe {

	Universe::From_Body(
		String::from("Universe:root"),

		UniverseFields::Struct {
			CarrierSorts: Sorts,
			Graph: ContainerGraph::New(),
			Members,
			..UniverseFields::Struct::default()
		},
	)
}

#[test]
fn Fn() {

	let Universe =
		Root(vec![Resolved("Entity:a")], SortKind::Enum::ALL.to_vec());

	assert_eq!(Universe.NoticeID, "Universe:root");

	assert!(Universe.Validate().is_ok());

	assert!(Universe.Validate_Membership().is_ok());

	assert!(Universe.Excludes_Self());

	assert_eq!(Universe.Sort_Count(), SortKind::Enum::ALL.len());

	assert!(Universe.Body.Graph.Is_Acyclic());

	let Self_Member = Root(
		vec![Resolved("Entity:a"), Resolved("Universe:root")],

		SortKind::Enum::ALL.to_vec(),
	);

	assert!(Self_Member.Validate().is_ok());

	assert!(Self_Member.Validate_Membership().is_err());

	assert!(!Self_Member.Excludes_Self());

	let Duplicate_Sort =
		Root(vec![], vec![SortKind::Enum::Entity, SortKind::Enum::Entity]);

	assert!(Duplicate_Sort.Validate().is_err());

	let Duplicate_Member = Universe::From_Body(
		String::from("Universe:root"),

		UniverseFields::Struct {
			Members: vec![Resolved("Entity:a")],
			Schema: vec![Resolved("Entity:a")],
			..UniverseFields::Struct::default()
		},
	);

	assert!(Duplicate_Member.Validate().is_err());

	let Invalid_Member =
		Root(vec![ContainerRef::Pending(String::new())], vec![]);

	assert!(Invalid_Member.Validate().is_err());

	let Empty = Root(vec![], vec![]);

	assert!(Empty.Validate().is_ok());

	assert!(Empty.Excludes_Self());

	assert_eq!(Empty.Sort_Count(), 0);
}
