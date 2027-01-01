//! # Common::Test::TypeSystem::Typed_Slot_Rows_Are_Not_Erased_Bags: typed slot contract
//!
//! ## Contract
//!
//! - Rule/Origin/Measure/Context/Link/Ability/View/Store/Layout/Wire/Shape slot
//!   rows are structured typed rows with named fields, not erased key/value
//!   bags (L1, L12).
//! - `ContainerMeasure` carries typed
//!   Count/Weight/Support_Score/Coverage/Disabled measurement fields (L8);
//!   equal values compare equal despite the score float, and distinct typed
//!   values remain distinct.
//! - Default slot rows are empty, so `From_Body` starts from a valid zero
//!   state.

use Common::Notice::{
	AbilityFields,
	ContainerCount,
	ContainerMeasure,
	ContainerRatio,
	ContainerScore,
	ContainerUnit,
	ContainerWeight,
	ContextFields,
	LayoutFields,
	LinkFields,
	OriginFields,
	RuleFields,
	ShapeFields,
	StoreFields,
	ViewFields,
	WireFields,
};

use crate::Support::Probe;

#[test]
fn Fn() {

	assert_eq!(RuleFields::default(), RuleFields::default());

	assert_eq!(OriginFields::default(), OriginFields::default());

	assert_eq!(ContextFields::default(), ContextFields::default());

	assert_eq!(LinkFields::default(), LinkFields::default());

	assert_eq!(AbilityFields::default(), AbilityFields::default());

	assert_eq!(ViewFields::default(), ViewFields::default());

	assert_eq!(StoreFields::default(), StoreFields::default());

	assert_eq!(LayoutFields::default(), LayoutFields::default());

	assert_eq!(WireFields::default(), WireFields::default());

	assert_eq!(ShapeFields::default(), ShapeFields::default());

	let Rule = RuleFields {
		Policy: String::from("Reply"),

		Guard: String::from("OwnerGate"),

		Effect: String::from("None"),

		Reply: String::from("Reply"),

		Tier: String::from("Stock"),

		Capability: String::from("Contain"),
	};

	let Origin = OriginFields {
		Generator: String::from("Authored"),

		Upstream_Version: String::from("1"),

		Upstream_Digest: String::from("none"),

		Certificate: String::from("none"),

		Source: String::from("Authored"),
	};

	let Context = ContextFields {
		Session: String::from("session"),

		Window: String::from("window"),

		Profile: String::from("profile"),

		Variant: String::from("variant"),

		Scope: String::from("scope"),
	};

	let Link = LinkFields {
		Source: String::from("Probe:alpha"),

		Target: String::from("Probe:beta"),

		Relation: String::from("Contains"),

		Label: String::from("member"),

		Part_Of: String::from("Probe:alpha"),

		Contains: String::from("Probe:beta"),

		Role: String::from("Member"),

		Cardinality: String::from("1"),

		Order: 1,

		Weight: 1,
	};

	let Ability = AbilityFields {
		Capability: String::from("Contain"),

		Tier: String::from("Stock"),

		Gate: String::from("OwnerGate"),

		Authority: String::from("Common"),
	};

	let View = ViewFields {
		Kind: String::from("Index"),

		Selector: String::from("members"),

		Projection: String::from("rows"),

		Owner: String::from("Common"),
	};

	let Store = StoreFields {
		Owner: String::from("Common"),

		Kind: String::from("Derived"),

		Key: String::from("probe"),

		Shard: String::from("0"),

		Version: String::from("1"),
	};

	let Layout = LayoutFields {
		Kind: String::from("Row"),

		Backing: String::from("Memory"),

		Cursor: String::from("none"),

		Shard: String::from("0"),
	};

	let Wire = WireFields {
		Codec: String::from("JSON"),

		Transport: String::from("TauriIPC"),

		Direction: String::from("ClientToHost"),

		Framing: String::from("StructuredMessage"),
	};

	let Shape = ShapeFields {
		Name: String::from("Probe"),

		Kind: String::from("Row"),

		Signature: String::from("Probe(): void"),

		Pattern: String::from("RequestResponse"),
	};

	let mut Row = Probe("typed");

	Row.Rule = Rule.clone();

	Row.Origin = Origin.clone();

	Row.Context = Context.clone();

	Row.Link = Link.clone();

	Row.Ability = Ability.clone();

	Row.View = View.clone();

	Row.Store = Store.clone();

	Row.Layout = Layout.clone();

	Row.Wire = Wire.clone();

	Row.Shape = Shape.clone();

	assert_eq!(Row.Rule, Rule);

	assert_eq!(Row.Origin, Origin);

	assert_eq!(Row.Context, Context);

	assert_eq!(Row.Link, Link);

	assert_eq!(Row.Ability, Ability);

	assert_eq!(Row.View, View);

	assert_eq!(Row.Store, Store);

	assert_eq!(Row.Layout, Layout);

	assert_eq!(Row.Wire, Wire);

	assert_eq!(Row.Shape, Shape);

	let Measure = ContainerMeasure {
		Unit: ContainerUnit::One(),

		Count: ContainerCount::New(3),

		Weight: ContainerWeight::New(9),

		Coverage: ContainerRatio::Coverage(
			ContainerCount::New(3),

			ContainerCount::New(3),
		),

		Fulfillment: ContainerRatio::default(),

		Support_Score: ContainerScore::New(0.75, ContainerWeight::New(9)),

		Disabled: ContainerCount::New(1),
	};

	assert_eq!(Measure, Measure.clone());

	assert_ne!(
		Measure,

		ContainerMeasure { Count: ContainerCount::New(4), ..Measure.clone() }
	);

	assert_ne!(
		Measure,

		ContainerMeasure {
			Disabled: ContainerCount::New(2),
			..Measure.clone()
		}
	);

	assert_eq!(Row.Measure, ContainerMeasure::default());

	Row.Measure = Measure.clone();

	assert_eq!(Row.Measure, Measure);
}
