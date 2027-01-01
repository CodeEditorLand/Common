//! # Surface::Measurement: counts and weighted support score over SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - The one typed measure slot payload is the canonical
//!   `Notice::ContainerMeasure` value (`Container<Subject>.Measure` slot):
//!   `Unit`, `Count: ContainerCount`, `Weight: ContainerWeight`, `Coverage:
//!   ContainerRatio`, `Fulfillment: ContainerRatio`, `Support_Score:
//!   ContainerScore`, `Disabled: ContainerCount`.
//! - `Struct` is the compatibility aggregate view over descriptor rows: it
//!   carries the canonical `ContainerMeasure` value in `Measure` and adds the
//!   per-dimension breakdown maps, `Total`, `Missing_Or_Stub` and the
//!   enabled/disabled weights. Scalar measure fields resolve through `Deref` to
//!   `Measure`.
//! - `Count(Rows)` counts every descriptor row by dimension and computes the
//!   weighted support score; `Disabled` weight is excluded and reported
//!   separately from `Missing`/`Stub`.

pub use crate::Notice::ContainerMeasure;

/// Aggregated counts and weighted support score over descriptor rows.
///
/// Compatibility view over the canonical `Notice::ContainerMeasure` measure
/// value.
#[derive(Debug, Clone, PartialEq)]
pub struct Struct {
	/// Canonical typed measure value (`Count` mirrors `Total`).
	pub Measure: ContainerMeasure,

	/// Total typed member rows (mirrors `Measure.Count`).
	pub Total: usize,

	/// Counts by `SurfaceKind` label.
	pub ByKind: BTreeMap<String, usize>,

	/// Counts by `Pattern` label.
	pub ByPattern: BTreeMap<String, usize>,

	/// Counts by `Family` label.
	pub ByFamily: BTreeMap<String, usize>,

	/// Counts by `Owner` label.
	pub ByOwner: BTreeMap<String, usize>,

	/// Counts by lifecycle `State` label.
	pub ByState: BTreeMap<String, usize>,

	/// Counts by `Implementation` label.
	pub ByImplementation: BTreeMap<String, usize>,

	/// Counts by `Verification` label.
	pub ByVerification: BTreeMap<String, usize>,

	/// Counts by capability/service aggregate label.
	pub ByCapability: BTreeMap<String, usize>,

	/// Counts by feature/area aggregate label.
	pub ByFeature: BTreeMap<String, usize>,

	/// Rows whose implementation is Stub or Missing.
	pub Missing_Or_Stub: usize,

	/// Weight of enabled rows.
	pub Enabled_Weight: u64,

	/// Weight of disabled rows.
	pub Disabled_Weight: u64,
}

impl std::ops::Deref for Struct {
	type Target = ContainerMeasure;

	fn deref(&self) -> &ContainerMeasure { &self.Measure }
}

impl Struct {
	/// Projects the aggregate onto the canonical Container measurement algebra.
	pub fn As_Container(&self) -> ContainerMeasure { self.Measure.clone() }

	/// Coverage ratio as the canonical Container ratio (enabled weight over
	/// total weight).
	pub fn Weight_Coverage(&self) -> crate::Notice::ContainerRatio {
		crate::Notice::ContainerRatio::Coverage(
			ContainerCount::New(self.Enabled_Weight),
			ContainerCount::New(self.Measure.Weight.Value()),
		)
	}

	/// Counts every descriptor row by dimension and computes the weighted
	/// support score.
	pub fn Count(Rows: &[super::Descriptor::Struct]) -> Self {
		Self::Count_Bodies(Rows.iter())
	}

	/// Counts every canonical `Notice<SurfaceKind>` row body without cloning.
	pub fn Count_Notices(Rows: &[crate::Notice::SurfaceDescriptor]) -> Self {
		Self::Count_Bodies(Rows.iter().map(|Each| &Each.Body))
	}

	/// Single-pass counter over borrowed descriptor bodies.
	pub fn Count_Bodies<
		'a,
		I: IntoIterator<Item = &'a super::Descriptor::Struct>,
	>(
		Rows: I,
	) -> Self {
		let mut Out = Self {
			Measure: ContainerMeasure::default(),

			Total: 0,

			ByKind: BTreeMap::new(),

			ByPattern: BTreeMap::new(),

			ByFamily: BTreeMap::new(),

			ByOwner: BTreeMap::new(),

			ByState: BTreeMap::new(),

			ByImplementation: BTreeMap::new(),

			ByVerification: BTreeMap::new(),

			ByCapability: BTreeMap::new(),

			ByFeature: BTreeMap::new(),

			Missing_Or_Stub: 0,

			Enabled_Weight: 0,

			Disabled_Weight: 0,
		};

		let mut Score_Sum: u128 = 0;

		for Row in Rows {
			Out.Total += 1;

			Out.Measure.Count += ContainerCount::New(1);

			Out.Measure.Weight += ContainerWeight::New(u64::from(Row.Weight));

			*Out.ByKind.entry(Row.Kind.As_Str().to_string()).or_insert(0) += 1;

			*Out.ByPattern
				.entry(Row.Pattern.As_Str().to_string())
				.or_insert(0) += 1;

			*Out.ByFamily.entry(Row.Family.clone()).or_insert(0) += 1;

			*Out.ByOwner.entry(Row.Owner.clone()).or_insert(0) += 1;

			*Out.ByState.entry(Row.State.As_Str().to_string()).or_insert(0) +=
				1;

			*Out.ByImplementation
				.entry(Row.Implementation.As_Str().to_string())
				.or_insert(0) += 1;

			*Out.ByVerification
				.entry(Row.Verification.As_Str().to_string())
				.or_insert(0) += 1;

			if !Row.Capability.is_empty() {
				*Out.ByCapability.entry(Row.Capability.clone()).or_insert(0) +=
					1;
			}

			if !Row.Family.is_empty() {
				*Out.ByFeature.entry(Row.Family.clone()).or_insert(0) += 1;
			}

			if Row.Implementation.Is_Disabled() {
				Out.Measure.Disabled += ContainerCount::New(1);

				Out.Disabled_Weight += u64::from(Row.Weight);

				continue;
			}

			if Row.Implementation.Is_Missing_Or_Stub() {
				Out.Missing_Or_Stub += 1;
			}

			let Weight = u64::from(Row.Weight);

			Out.Enabled_Weight += Weight;

			let Unit_Score = u64::from(Row.State.Score())
				* u64::from(Row.Implementation.Score())
				* u64::from(Row.Verification.Score())
				/ 10_000;

			Score_Sum += u128::from(Weight) * u128::from(Unit_Score);
		}

		if Out.Enabled_Weight > 0 {
			let Score = (Score_Sum as f64) / (Out.Enabled_Weight as f64);

			Out.Measure.Support_Score = ContainerScore::New(
				Score,
				ContainerWeight::New(Out.Enabled_Weight),
			);
		}

		Out.Measure.Coverage = ContainerRatio::Coverage(
			ContainerCount::New(Out.Enabled_Weight),
			ContainerCount::New(Out.Measure.Weight.Value()),
		);

		Out
	}

	/// One-line human summary of the measurement.
	pub fn Summary(&self) -> String {
		format!(
			"notice-surface rows={} weight={} support={:.2} disabled={} missing_or_stub={}",
			self.Total,
			self.Measure.Weight.Value(),
			self.Measure.Support_Score.Value(),
			self.Measure.Disabled.Value(),
			self.Missing_Or_Stub
		)
	}
}

use std::collections::BTreeMap;

use crate::Notice::{
	ContainerCount,
	ContainerRatio,
	ContainerScore,
	ContainerWeight,
};
