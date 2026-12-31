//! # Common::Test::TypeSystem::Row_Is_Container_And_Notice_One_Primitive: Row/Notice alias contract
//!
//! ## Contract
//!
//! - `Row<Subject>` and `Notice<Subject>` are the same type; one value is both
//!   the Item view (`NoticeID`, `Body`, `Status`) and the Container view (slots,
//!   facets, channel).
//! - `From_Body` fills identity/body and defaults Status to Declared and every
//!   other typed slot; `Project` returns the typed body unchanged (L10).
//! - `Describe` and `Measure_Text` carry Kind::Name and NoticeID; `Validate` and
//!   `Verify` agree for the core row (L1, L12).
//! - `Link<R>` and `Edge<R>` are one relation-row alias.

use Common::Notice::{
	Contains,
	Edge,
	Link,
	Notice,
	NoticeStatus,
	Row,
};

use crate::Support::{Probe, ProbeBody, ProbeKind};

#[test]
fn Fn() {
	let Value: Row<ProbeKind> = Probe("alpha");

	let Value: Notice<ProbeKind> = Value;

	assert_eq!(Value.NoticeID, "Probe:alpha");

	assert_eq!(Value.Status, NoticeStatus::Enum::Declared);

	assert_eq!(Value.Body, ProbeBody { Name: String::from("alpha") });

	assert_eq!(Value.Project(), ProbeBody { Name: String::from("alpha") });

	assert_eq!(Value.Describe(), "Probe:Probe:alpha");

	assert!(Value.Measure_Text().starts_with("container Probe:"));

	assert!(Value.Validate().is_ok());

	assert_eq!(Value.Verify(), Value.Validate());

	assert!(Value.Facets.Is_Empty());

	let _Same_Relation_Row: Option<Edge<Contains>> = None;

	let _Link_Row: Option<Link<Contains>> = _Same_Relation_Row;
}
