//! # Common::Test::TypeSystem::Measurement_Laws_Disjoint_Additivity_And_Dimensions: measurement algebra contract
//!
//! ## Contract
//!
//! - Container is the single unit of measurement: 1 Container = 1 C
//!   (`ContainerUnit::Symbol == "C"`), and Count/Weight/Ratio are distinct
//!   typed quantities (L8).
//! - `ContainerCount`/`ContainerWeight` add with overflow-safe checked and
//!   saturating forms; ratios refuse a positive numerator over a zero
//!   denominator; Coverage/Fulfillment/Progress are numerator/denominator
//!   ratios.
//! - `ContainerDimension` is closed: labels round-trip, unknown labels refuse,
//!   and every dimension's unit is the one Container unit.
//! - Range/Delta/Rate/Score validate their invariants (start <= end, positive
//!   count needs non-empty span, finite 0..=100 score).
//! - `ContainerMeasure` is the canonical typed Measure slot payload; Add adds
//!   Count/Weight/Disabled without double counting; ratios validate.

use std::collections::BTreeSet;

use Common::Notice::{
	C,
	ContainerCount,
	ContainerDelta,
	ContainerDiff,
	ContainerDimension,
	ContainerHistogram,
	ContainerMeasure,
	ContainerQuantity,
	ContainerRange,
	ContainerRate,
	ContainerRatio,
	ContainerSample,
	ContainerScore,
	ContainerSeries,
	ContainerUnit,
	ContainerWeight,
	CoverageDimension,
	WeightDimension,
};

#[test]
fn Fn() {

	assert_eq!(ContainerUnit::Symbol, "C");

	assert_eq!(ContainerUnit::One(), ContainerUnit);

	assert_eq!(ContainerUnit::default(), C);

	assert_eq!(format!("{}", ContainerUnit), "C");

	assert_eq!(ContainerCount::New(3).Value(), 3);

	assert_eq!(ContainerCount::One().As_U64(), 1);

	assert_eq!(ContainerCount::Zero().Value(), 0);

	assert_eq!(
		ContainerCount::New(u64::MAX).Checked_Add(ContainerCount::New(1)),

		None
	);

	assert_eq!(
		ContainerCount::New(u64::MAX).Saturating_Add(ContainerCount::New(1)),

		ContainerCount::New(u64::MAX)
	);

	assert_eq!(
		ContainerCount::New(5).Saturating_Sub(ContainerCount::New(2)),

		ContainerCount::New(3)
	);

	assert_eq!(
		ContainerCount::New(5).Saturating_Sub(ContainerCount::New(9)),

		ContainerCount::New(0)
	);

	assert_eq!(
		ContainerCount::New(2) + ContainerCount::New(3),

		ContainerCount::New(5)
	);

	let Summed: ContainerCount =
		[ContainerCount::New(1), ContainerCount::New(2)].into_iter().sum();

	assert_eq!(Summed, ContainerCount::New(3));

	assert_eq!(format!("{}", ContainerCount::New(3)), "3C");

	assert_eq!(ContainerWeight::New(4).Value(), 4);

	assert_eq!(
		ContainerWeight::New(2) + ContainerWeight::New(3),

		ContainerWeight::New(5)
	);

	assert_eq!(format!("{}", ContainerWeight::New(4)), "4w");

	let Ratio = ContainerRatio::Coverage(
		ContainerCount::New(3),

		ContainerCount::New(4),
	);

	assert_eq!(Ratio.Value(), Some(0.75));

	assert_eq!(Ratio.Ratio(), 0.75);

	assert_eq!(Ratio.Percent(), 75.0);

	assert!(!Ratio.Is_Empty());

	assert!(Ratio.Validate().is_ok());

	let Empty = ContainerRatio::default();

	assert_eq!(Empty.Value(), None);

	assert_eq!(Empty.Ratio(), 0.0);

	assert!(Empty.Is_Empty());

	assert!(Empty.Validate().is_ok());

	let Invalid =
		ContainerRatio::New(ContainerCount::New(1), ContainerCount::Zero());

	assert_eq!(Invalid.Value(), None);

	assert!(Invalid.Validate().is_err());

	assert_eq!(
		ContainerRatio::Fulfillment(
			ContainerCount::New(1),

			ContainerCount::New(2)
		)
		.Value(),

		Some(0.5)
	);

	assert_eq!(
		ContainerRatio::Progress(
			ContainerCount::New(2),

			ContainerCount::New(5)
		)
		.Value(),

		Some(0.4)
	);

	let mut Dimensions = BTreeSet::new();

	for Dimension in ContainerDimension::Enum::ALL {
		assert_eq!(
			ContainerDimension::Enum::From_Str(Dimension.As_Str()),

			Some(*Dimension)
		);

		assert!(Dimensions.insert(Dimension.As_Str()));

		assert_eq!(Dimension.Unit(), ContainerUnit);
	}

	assert_eq!(ContainerDimension::Enum::From_Str(""), None);

	assert_eq!(ContainerDimension::Enum::From_Str("Unknown"), None);

	assert_eq!(
		ContainerDimension::Enum::default(),

		ContainerDimension::Enum::Count
	);

	let Coverage = ContainerQuantity::<CoverageDimension>::New(
		ContainerCount::New(2),

		ContainerWeight::New(5),
	);

	assert_eq!(Coverage.Dimension(), ContainerDimension::Enum::Coverage);

	assert_eq!(Coverage.Count, ContainerCount::New(2));

	assert_eq!(Coverage.Weight, ContainerWeight::New(5));

	assert_eq!(
		ContainerQuantity::<WeightDimension>::New(
			ContainerCount::Zero(),

			ContainerWeight::New(1)
		)
		.Dimension(),

		ContainerDimension::Enum::Weight
	);

	let Range =
		ContainerRange::New(ContainerCount::New(1), ContainerCount::New(3));

	assert_eq!(Range.Len(), ContainerCount::New(2));

	assert!(!Range.Is_Empty());

	assert!(Range.Contains(ContainerCount::New(1)));

	assert!(Range.Contains(ContainerCount::New(2)));

	assert!(!Range.Contains(ContainerCount::New(3)));

	assert!(!Range.Contains(ContainerCount::Zero()));

	assert!(Range.Validate().is_ok());

	let Reversed =
		ContainerRange::New(ContainerCount::New(3), ContainerCount::New(1));

	assert!(Reversed.Is_Empty());

	assert_eq!(Reversed.Len(), ContainerCount::Zero());

	assert!(Reversed.Validate().is_err());

	assert!(
		ContainerRange::New(ContainerCount::New(2), ContainerCount::New(2))
			.Is_Empty()
	);

	assert!(
		ContainerRange::New(ContainerCount::New(2), ContainerCount::New(2))
			.Validate()
			.is_ok()
	);

	let Delta = ContainerDelta::New(
		ContainerCount::New(2),

		ContainerCount::New(1),

		ContainerCount::New(3),
	);

	assert_eq!(Delta.Total(), ContainerCount::New(6));

	assert_eq!(Delta.Net(), 1);

	assert!(!Delta.Is_Empty());

	assert!(ContainerDelta::default().Is_Empty());

	let _: ContainerDiff = Delta;

	let Rate = ContainerRate::New(
		ContainerCount::New(4),

		ContainerRange::New(ContainerCount::Zero(), ContainerCount::New(2)),
	);

	assert_eq!(Rate.Value(), Some(2.0));

	assert!(Rate.Validate().is_ok());

	let Empty_Span = ContainerRate::New(
		ContainerCount::New(1),

		ContainerRange::New(ContainerCount::New(1), ContainerCount::New(1)),
	);

	assert_eq!(Empty_Span.Value(), None);

	assert!(Empty_Span.Validate().is_err());

	assert!(
		ContainerRate::New(
			ContainerCount::Zero(),

			ContainerRange::New(ContainerCount::New(1), ContainerCount::New(1)),
		)
		.Validate()
		.is_ok()
	);

	let Score = ContainerScore::New(80.0, ContainerWeight::New(2));

	assert_eq!(Score.Value(), 80.0);

	assert!(Score.Validate().is_ok());

	assert!(
		ContainerScore::New(101.0, ContainerWeight::New(1)).Validate().is_err()
	);

	assert!(
		ContainerScore::New(-1.0, ContainerWeight::New(1)).Validate().is_err()
	);

	assert!(
		ContainerScore::New(f64::NAN, ContainerWeight::New(1))
			.Validate()
			.is_err()
	);

	let Measure = ContainerMeasure {
		Unit: ContainerUnit::One(),

		Count: ContainerCount::New(4),

		Weight: ContainerWeight::New(10),

		Coverage: ContainerRatio::Coverage(
			ContainerCount::New(3),

			ContainerCount::New(4),
		),

		Fulfillment: ContainerRatio::default(),

		Support_Score: ContainerScore::New(80.0, ContainerWeight::New(10)),

		Disabled: ContainerCount::New(1),
	};

	assert_eq!(Measure.Unit, ContainerUnit);

	assert_eq!(Measure.Count, ContainerCount::New(4));

	assert_eq!(Measure.Weight, ContainerWeight::New(10));

	assert_eq!(Measure.Disabled, ContainerCount::New(1));

	assert_eq!(
		Measure.Coverage,

		ContainerRatio::Coverage(
			ContainerCount::New(3),

			ContainerCount::New(4)
		)
	);

	assert_eq!(Measure.Fulfillment, ContainerRatio::default());

	assert_eq!(
		Measure.Support_Score,

		ContainerScore::New(80.0, ContainerWeight::New(10))
	);

	assert!(Measure.Validate().is_ok());

	let Zero = ContainerMeasure::default();

	assert_eq!(
		Zero.Coverage,

		ContainerRatio::New(ContainerCount::Zero(), ContainerCount::Zero())
	);

	assert!(Zero.Validate().is_ok());

	let mut Total = Measure.clone();

	Total.Add(&Measure);

	assert_eq!(Total.Count, ContainerCount::New(8));

	assert_eq!(Total.Weight, ContainerWeight::New(20));

	assert_eq!(Total.Disabled, ContainerCount::New(2));

	assert_eq!(
		ContainerMeasure::Coverage_Of(
			ContainerCount::New(1),

			ContainerCount::New(2)
		),

		ContainerRatio::Coverage(
			ContainerCount::New(1),

			ContainerCount::New(2)
		)
	);

	assert_eq!(
		ContainerMeasure::Fulfillment_Of(
			ContainerCount::New(1),

			ContainerCount::New(2)
		),

		ContainerRatio::Fulfillment(
			ContainerCount::New(1),

			ContainerCount::New(2)
		)
	);

	assert_eq!(
		ContainerMeasure::Progress_Of(
			ContainerCount::New(1),

			ContainerCount::New(2)
		),

		ContainerRatio::Progress(
			ContainerCount::New(1),

			ContainerCount::New(2)
		)
	);

	let Sample = ContainerSample {
		Dimension: ContainerDimension::Enum::Coverage,

		Value: ContainerCount::New(1),

		Weight: ContainerWeight::New(2),
	};

	let Series = ContainerSeries {
		Dimension: ContainerDimension::Enum::Coverage,

		Samples: vec![Sample],
	};

	assert_eq!(Series.Samples.len(), 1);

	let Histogram = ContainerHistogram {
		Dimension: ContainerDimension::Enum::Coverage,

		Buckets: vec![Range],

		Counts: vec![ContainerCount::New(1)],
	};

	assert_eq!(Histogram.Buckets.len(), Histogram.Counts.len());
}
