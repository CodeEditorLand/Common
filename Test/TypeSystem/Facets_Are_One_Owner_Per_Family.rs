//! # Common::Test::TypeSystem::Facets_Are_One_Owner_Per_Family: facet collection contract
//!
//! ## Contract
//!
//! - `Facets` is a typed collection keyed by the closed `NoticeFacet` family:
//!   inserting a second row for the same family replaces it (one owner per
//!   facet, L5) while other families stay intact.
//! - `Get` returns `None` for an absent family (L7); `Len`/`Is_Empty` reflect
//!   the keyed set; `Validate` accepts valid facet rows.
//! - Every `NoticeFacet` label round-trips through `From_Str`, labels are
//!   unique, and every facet declares canonical fields.
//! - A facet row attached to a Notice row is the same typed collection in the
//!   row's `Facets` slot.

use std::collections::BTreeSet;

use Common::Notice::{Facet, FacetRow, Facets, NoticeFacet};

use crate::Support::Probe;

fn Facet_Row(Family: NoticeFacet::Enum, Value: &str) -> Facet {

	Facet::From_Body(
		format!("Facet:{}", Family.As_Str()),

		FacetRow::Struct {
			ID: format!("Facet:{}", Family.As_Str()),
			Facet: Family,
			Subject: String::from("Probe:alpha"),
			Name: Family.As_Str().to_string(),
			Value: Value.to_string(),
			Source: String::from("Authored"),
			Provenance: String::from("Test"),
			Weight: 1,
		},
	)
}

#[test]
fn Fn() {

	let mut Collection = Facets::New();

	assert!(Collection.Is_Empty());

	assert_eq!(Collection.Len(), 0);

	assert!(Collection.Get(NoticeFacet::Enum::Security).is_none());

	Collection.Insert(Facet_Row(NoticeFacet::Enum::Security, "first"));

	Collection.Insert(Facet_Row(NoticeFacet::Enum::Security, "second"));

	assert_eq!(Collection.Len(), 1);

	assert_eq!(
		Collection
			.Get(NoticeFacet::Enum::Security)
			.map(|Row| Row.Body.Value.as_str()),

		Some("second")
	);

	Collection.Insert(Facet_Row(NoticeFacet::Enum::Diagnostics, "diag"));

	assert_eq!(Collection.Len(), 2);

	assert!(Collection.Get(NoticeFacet::Enum::Audit).is_none());

	assert!(Collection.Validate().is_ok());

	let mut Row = Probe("alpha");

	Row.Facets = Collection;

	assert_eq!(Row.Facets.Len(), 2);

	assert_eq!(
		Row.Facets
			.Get(NoticeFacet::Enum::Diagnostics)
			.map(|Facet| Facet.Body.Value.as_str()),

		Some("diag")
	);

	let mut Labels = BTreeSet::new();

	for Family in NoticeFacet::Enum::ALL {
		assert_eq!(NoticeFacet::Enum::From_Str(Family.As_Str()), Some(*Family));

		assert!(
			Labels.insert(Family.As_Str()),

			"facet label {} must be unique",

			Family.As_Str()
		);

		assert!(!Family.Fields().is_empty());
	}

	assert_eq!(NoticeFacet::Enum::From_Str(""), None);

	assert_eq!(NoticeFacet::Enum::From_Str("Unknown"), None);
}
