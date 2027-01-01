//! # Common::Test::TypeSystem::Carrier_Sort_And_Entity_Sum: sort stratification and Entity sum contract
//!
//! ## Contract
//!
//! - `SortKind` is closed: labels round-trip, unknown labels refuse, and levels
//!   stratify Schema/Value below Entity below Graph/Process below Universe.
//! - `Carrier<S>` wraps the sort payload: `New`/`Value_Of`/`Into_Value`
//!   preserve the value and `Sort_Name`/`Sort_Level` report the sort marker
//!   (L1, L11).
//! - `Entity` is the closed sum Container | Link | Facet | Channel |
//!   Placeholder | Atom; `Kind_Of` reports each variant's `EntityKind` (L12).
//! - `Atom` variants are distinct primitive payloads: equal payloads compare
//!   equal, different variants never alias, and `Option(None)` is not `Null`.
//! - `ContainerRef` validates resolved/pending identities and exposes absence
//!   explicitly (`EntityID` is `None` for inline/pending; L7).

use std::collections::BTreeSet;

use Common::Notice::{
	Atom,
	Carrier,
	Channel,
	ChannelNotice,
	ContainerFields,
	ContainerRef,
	Contains,
	Entity,
	EntityKind,
	EntitySort,
	Facet,
	FacetRow,
	Link,
	Nest,
	NoticeFacet,
	Placeholder,
	PlaceholderFields,
	PlaceholderState,
	RelationKind,
	RelationRow,
	SchemaFields,
	SchemaSort,
	SortKind,
	ValueSort,
};

#[test]
fn Fn() {

	let mut Labels = BTreeSet::new();

	for Sort in SortKind::Enum::ALL {
		assert_eq!(SortKind::Enum::From_Str(Sort.As_Str()), Some(*Sort));

		assert!(Labels.insert(Sort.As_Str()));
	}

	assert_eq!(SortKind::Enum::From_Str(""), None);

	assert_eq!(SortKind::Enum::From_Str("Unknown"), None);

	assert_eq!(SortKind::Enum::default(), SortKind::Enum::Schema);

	assert!(SortKind::Enum::Schema.Level() < SortKind::Enum::Entity.Level());

	assert!(SortKind::Enum::Entity.Level() < SortKind::Enum::Universe.Level());

	let Highest = SortKind::Enum::ALL
		.iter()
		.map(|Sort| Sort.Level())
		.max()
		.expect("non-empty sorts");

	assert_eq!(SortKind::Enum::Universe.Level(), Highest);

	let Schema = Carrier::<SchemaSort>::New(SchemaFields::Struct {
		Name: String::from("ProbeSchema"),
		Columns: vec![String::from("Name")],
		Shape: String::from("ProbeSchema"),
		Version: String::from("1"),
	});

	assert_eq!(Schema.Sort_Name(), "Schema");

	assert_eq!(Schema.Sort_Level(), 0);

	assert_eq!(Schema.Value_Of().Name, "ProbeSchema");

	let Value = Carrier::<ValueSort>::New(Atom::Text(String::from("text")));

	assert_eq!(Value.Sort_Name(), "Value");

	assert_eq!(Value.Into_Value(), Atom::Text(String::from("text")));

	let Entity =
		Carrier::<EntitySort>::New(Entity::Atom(Atom::Text(String::from("x"))));

	assert_eq!(Entity.Sort_Name(), "Entity");

	assert_eq!(Entity.Sort_Level(), 1);

	assert_eq!(Entity.Value_Of().Kind_Of(), EntityKind::Enum::Atom);

	let mut Kind_Labels = BTreeSet::new();

	for Kind in EntityKind::Enum::ALL {
		assert_eq!(EntityKind::Enum::From_Str(Kind.As_Str()), Some(*Kind));

		assert!(Kind_Labels.insert(Kind.As_Str()));
	}

	assert_eq!(EntityKind::Enum::From_Str("Unknown"), None);

	let Nest_Row = Nest::From_Body(
		String::from("Container:root"),

		ContainerFields::Struct {
			Kind: String::from("Container"),
			Label: String::from("root"),
		},
	);

	assert!(Nest_Row.Validate().is_ok());

	let Link_Row = Link::<Contains>::New(
		String::from("Container:root"),

		String::from("Entity:child"),

		String::from("member"),
	);

	let Facet_Row = Facet::From_Body(
		String::from("Facet:Security"),

		FacetRow::Struct {
			ID: String::from("Facet:Security"),
			Facet: NoticeFacet::Enum::Security,
			Subject: String::from("Container:root"),
			Name: String::from("Security"),
			Value: String::from("guard"),
			Source: String::from("Authored"),
			Provenance: String::from("Test"),
			Weight: 1,
		},
	);

	let Channel_Row = ChannelNotice::From_Body(
		String::from("Channel:probe"),

		Channel::default(),
	);

	let Placeholder_Row = Placeholder::From_Body(
		String::from("Placeholder:Member"),

		PlaceholderFields::Struct {
			Slot: String::from("Member"),
			State: PlaceholderState::Enum::Missing,
			..PlaceholderFields::Struct::default()
		},
	);

	assert_eq!(
		Entity::<Nest>::Container(Nest_Row).Kind_Of(),

		EntityKind::Enum::Container
	);

	assert_eq!(
		Entity::<Nest>::Link(Link_Row.Body.clone()).Kind_Of(),

		EntityKind::Enum::Link
	);

	assert_eq!(
		Entity::<Nest>::Facet(Facet_Row).Kind_Of(),

		EntityKind::Enum::Facet
	);

	assert_eq!(
		Entity::<Nest>::Channel(Channel_Row).Kind_Of(),

		EntityKind::Enum::Channel
	);

	assert_eq!(
		Entity::<Nest>::Placeholder(Placeholder_Row).Kind_Of(),

		EntityKind::Enum::Placeholder
	);

	assert_eq!(
		Entity::<Nest>::Atom(Atom::Null).Kind_Of(),

		EntityKind::Enum::Atom
	);

	assert_eq!(Atom::Number(1.0), Atom::Number(1.0));

	assert_ne!(Atom::Number(1.0), Atom::Number(2.0));

	assert_ne!(Atom::Text(String::from("a")), Atom::Value(String::from("a")));

	assert_ne!(Atom::Option(None), Atom::Null);

	assert_eq!(
		Atom::List(vec![Atom::Text(String::from("a"))]),

		Atom::List(vec![Atom::Text(String::from("a"))])
	);

	assert_eq!(
		Atom::Result(Ok(Box::new(Atom::Text(String::from("ok"))))),

		Atom::Result(Ok(Box::new(Atom::Text(String::from("ok")))))
	);

	let Resolved =
		ContainerRef::Resolved(String::from("Entity:a"), String::from("Kind"));

	assert_eq!(Resolved.EntityID(), Some("Entity:a"));

	assert!(Resolved.Is_Resolved());

	assert!(!Resolved.Is_Pending());

	assert!(Resolved.Validate().is_ok());

	assert!(
		ContainerRef::Resolved(String::new(), String::from("Kind"))
			.Validate()
			.is_err()
	);

	assert!(ContainerRef::Pending(String::new()).Validate().is_err());

	assert!(ContainerRef::Pending(String::from("Placeholder:p")).Is_Pending());

	assert_eq!(
		ContainerRef::Pending(String::from("Placeholder:p")).EntityID(),

		None
	);

	assert_eq!(ContainerRef::Inline(Atom::Null).EntityID(), None);

	assert!(ContainerRef::Inline(Atom::Null).Validate().is_ok());

	let _Relation = RelationRow::Struct {
		From: String::from("Entity:a"),

		To: String::from("Entity:b"),

		Relation: RelationKind::Enum::Contains,

		Label: String::new(),
	};
}
