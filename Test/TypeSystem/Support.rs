//! # Common::Test::TypeSystem::Support: test-local Kind, body and row helpers
//!
//! ## Contract
//!
//! - `ProbeKind` implements the canonical `Kind` trait with every typed slot
//!   bound, `Facets = Facets` and a `Validate` hook that refuses an empty Name.
//! - `Probe` builds one `Row<ProbeKind>` through `From_Body` with the canonical
//!   identity format and a typed `ProbeBody`.

use Common::Notice::{
	AbilityFields,
	Channel,
	ContainerMeasure,
	ContextFields,
	Facets,
	Kind,
	LayoutFields,
	LinkFields,
	NoticeStatus,
	OriginFields,
	RuleFields,
	ShapeFields,
	StoreFields,
	ViewFields,
	WireFields,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProbeKind;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProbeBody {

	pub Name: String,
}

impl Kind for ProbeKind {

	type Body = ProbeBody;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = Facets;

	const Name: &'static str = "Probe";

	fn Validate(Body: &Self::Body) -> Result<(), String> {
		if Body.Name.is_empty() {
			Err(String::from("Probe body requires Name"))
		} else {
			Ok(())
		}
	}
}

pub fn Probe(Name: &str) -> Common::Notice::Row<ProbeKind> {

	Common::Notice::Row::<ProbeKind>::From_Body(
		format!("Probe:{Name}"),

		ProbeBody { Name: Name.to_string() },
	)
}
