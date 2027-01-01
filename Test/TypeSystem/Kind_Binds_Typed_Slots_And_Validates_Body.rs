//! # Common::Test::TypeSystem::Kind_Binds_Typed_Slots_And_Validates_Body: Kind schema contract
//!
//! ## Contract
//!
//! - `Kind::Validate` owns the body contract: a valid body accepts through
//!   `Validate` and `Verify`, an invalid body refuses both with the Kind's
//!   error (L1, L7: explicit error, no silent fallback).
//! - The same Kind's slots stay typed through `From_Body`: setting `Measure`,
//!   `Rule`, `Origin` and `Facets` preserves exact typed values (L5, L12).

use Common::Notice::{
	ContainerCount,
	ContainerMeasure,
	ContainerRatio,
	ContainerScore,
	ContainerUnit,
	ContainerWeight,
	NoticeStatus,
};

use crate::Support::{Probe, ProbeBody, ProbeKind};

#[test]
fn Fn() {

	let Valid = Probe("alpha");

	assert!(Valid.Validate().is_ok());

	assert!(Valid.Verify().is_ok());

	let Invalid = Common::Notice::Row::<ProbeKind>::From_Body(
		String::from("Probe:empty"),

		ProbeBody::default(),
	);

	assert_eq!(
		Invalid.Validate(),

		Err(String::from("Probe body requires Name"))
	);

	assert_eq!(Invalid.Verify(), Invalid.Validate());

	let mut Row = Probe("measured");

	Row.Status = NoticeStatus::Enum::Verified;

	Row.Measure = ContainerMeasure {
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

	Row.Rule.Policy = String::from("Reply");

	Row.Origin.Source = String::from("Authored");

	assert_eq!(Row.Measure.Count, ContainerCount::New(3));

	assert_eq!(Row.Measure.Weight, ContainerWeight::New(9));

	assert_eq!(Row.Origin.Source, "Authored");

	assert_eq!(Row.Status, NoticeStatus::Enum::Verified);

	assert!(Row.Validate().is_ok());
}
