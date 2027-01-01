//! # Common::Test::TypeSystem::Link_New_Builds_Typed_Relation_Row: relation link contract
//!
//! ## Contract
//!
//! - `RelationKind` is closed: labels round-trip, unknown labels refuse, the
//!   default is Owns, and only Contains/PartOf are containment relations (L4).
//! - Each relation marker reports its closed relation value.
//! - `Link<R>::New(From, To, Label)` builds one typed link row whose identity
//!   is `From->To`, whose Source/Target/Relation_Of mirror the body, and whose
//!   relation is fixed by the marker R (L1, L2).
//! - `Edge<R>` is the same link row alias; `Validate` accepts the row.

use std::collections::BTreeSet;

use Common::Notice::{
	Contains,
	Describes,
	Edge,
	Issues,
	Link,
	Notifies,
	PartOf,
	RefersTo,
	Relation,
	RelationKind,
	RelationRow,
	StoredIn,
};

#[test]
fn Fn() {

	let mut Labels = BTreeSet::new();

	for Relation in RelationKind::Enum::ALL {
		assert_eq!(
			RelationKind::Enum::From_Str(Relation.As_Str()),

			Some(*Relation)
		);

		assert!(Labels.insert(Relation.As_Str()));

		assert_eq!(
			Relation.Is_Containment(),

			matches!(
				Relation,

				RelationKind::Enum::Contains | RelationKind::Enum::PartOf
			)
		);
	}

	assert_eq!(RelationKind::Enum::From_Str(""), None);

	assert_eq!(RelationKind::Enum::From_Str("Unknown"), None);

	assert_eq!(RelationKind::Enum::default(), RelationKind::Enum::Owns);

	assert_eq!(<Contains as Relation>::Relation, RelationKind::Enum::Contains);

	assert_eq!(<PartOf as Relation>::Relation, RelationKind::Enum::PartOf);

	assert_eq!(<RefersTo as Relation>::Relation, RelationKind::Enum::RefersTo);

	assert_eq!(<Notifies as Relation>::Relation, RelationKind::Enum::Notifies);

	assert_eq!(<StoredIn as Relation>::Relation, RelationKind::Enum::StoredIn);

	assert_eq!(<Issues as Relation>::Relation, RelationKind::Enum::Issues);

	assert_eq!(
		<Describes as Relation>::Relation,

		RelationKind::Enum::Describes
	);

	let Link_Row = Link::<Contains>::New(
		String::from("Container:root"),

		String::from("Entity:child"),

		String::from("member"),
	);

	assert_eq!(Link_Row.NoticeID, "Container:root->Entity:child");

	assert_eq!(Link_Row.Source(), "Container:root");

	assert_eq!(Link_Row.Target(), "Entity:child");

	assert_eq!(Link_Row.Relation_Of(), RelationKind::Enum::Contains);

	assert_eq!(Link_Row.Body.From, "Container:root");

	assert_eq!(Link_Row.Body.To, "Entity:child");

	assert_eq!(Link_Row.Body.Relation, RelationKind::Enum::Contains);

	assert_eq!(Link_Row.Body.Label, "member");

	assert!(Link_Row.Validate().is_ok());

	let Edge_Row: Edge<Contains> = Link_Row.clone();

	assert_eq!(Edge_Row, Link_Row);

	let Row: &RelationRow::Struct = &Link_Row;

	assert_eq!(Row.From, "Container:root");

	let Issued = Link::<Issues>::New(
		String::from("Container:root"),

		String::from("Entity:notice"),

		String::from("issues"),
	);

	assert_eq!(Issued.Relation_Of(), RelationKind::Enum::Issues);

	let Described = Link::<Describes>::New(
		String::from("Entity:notice"),

		String::from("Container:root"),

		String::from("describes"),
	);

	assert_eq!(Described.Relation_Of(), RelationKind::Enum::Describes);
}
