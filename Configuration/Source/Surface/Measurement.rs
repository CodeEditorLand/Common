//! # Surface::Measurement: counts and weighted support score over SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - The one typed measure row is the canonical `Notice::MeasureFields` row
//!   (`Notice<Subject>.Measure` slot): `Count`, `Weight`, `Support_Score`,
//!   `Coverage`, `Disabled`.
//! - `Struct` is the compatibility aggregate view over descriptor rows: it
//!   carries the canonical `MeasureFields` row in `Measure` and adds the
//!   per-dimension breakdown maps, `Total`, `Missing_Or_Stub` and the
//!   enabled/disabled weights. Scalar measure fields (`Count`, `Weight`,
//!   `Support_Score`, `Disabled`, `Coverage`) resolve through `Deref` to
//!   `Measure`.
//! - `Count(Rows)` counts every descriptor row by dimension and computes the
//!   weighted support score; `Disabled` weight is excluded and reported
//!   separately from `Missing`/`Stub`.

use std::collections::BTreeMap;

pub use crate::Notice::MeasureFields;

/// Aggregated counts and weighted support score over descriptor rows.
///
/// Compatibility view over the canonical `Notice::MeasureFields` measure row.
#[derive(Debug, Clone, PartialEq)]
pub struct Struct {
	/// Canonical typed measure row (`Count` mirrors `Total`).
	pub Measure:MeasureFields,

	/// Total typed member rows (mirrors `Measure.Count`).
	pub Total:usize,

	/// Counts by `SurfaceKind` label.
	pub ByKind:BTreeMap<String, usize>,

	/// Counts by `Pattern` label.
	pub ByPattern:BTreeMap<String, usize>,

	/// Counts by `Family` label.
	pub ByFamily:BTreeMap<String, usize>,

	/// Counts by `Owner` label.
	pub ByOwner:BTreeMap<String, usize>,

	/// Counts by lifecycle `State` label.
	pub ByState:BTreeMap<String, usize>,

	/// Counts by `Implementation` label.
	pub ByImplementation:BTreeMap<String, usize>,

	/// Counts by `Verification` label.
	pub ByVerification:BTreeMap<String, usize>,

	/// Counts by capability/service aggregate label.
	pub ByCapability:BTreeMap<String, usize>,

	/// Counts by feature/area aggregate label.
	pub ByFeature:BTreeMap<String, usize>,

	/// Rows whose implementation is Stub or Missing.
	pub Missing_Or_Stub:usize,

	/// Weight of enabled rows.
	pub Enabled_Weight:u64,

	/// Weight of disabled rows.
	pub Disabled_Weight:u64,
}

impl std::ops::Deref for Struct {
	type Target = MeasureFields;

	fn deref(&self) -> &MeasureFields { &self.Measure }
}

impl Struct {
	/// Counts every descriptor row by dimension and computes the weighted support score.
	pub fn Count(Rows:&[super::Descriptor::Struct]) -> Self {
		let mut Out = Self {
			Measure:MeasureFields::default(),
			Total:0,
			ByKind:BTreeMap::new(),
			ByPattern:BTreeMap::new(),
			ByFamily:BTreeMap::new(),
			ByOwner:BTreeMap::new(),
			ByState:BTreeMap::new(),
			ByImplementation:BTreeMap::new(),
			ByVerification:BTreeMap::new(),
			ByCapability:BTreeMap::new(),
			ByFeature:BTreeMap::new(),
			Missing_Or_Stub:0,
			Enabled_Weight:0,
			Disabled_Weight:0,
		};

		let mut Score_Sum:u128 = 0;

		for Row in Rows {
			Out.Total += 1;

			Out.Measure.Count += 1;

			Out.Measure.Weight += u64::from(Row.Weight);

			*Out.ByKind.entry(Row.Kind.As_Str().to_string()).or_insert(0) += 1;

			*Out.ByPattern.entry(Row.Pattern.As_Str().to_string()).or_insert(0) += 1;

			*Out.ByFamily.entry(Row.Family.clone()).or_insert(0) += 1;

			*Out.ByOwner.entry(Row.Owner.clone()).or_insert(0) += 1;

			*Out.ByState.entry(Row.State.As_Str().to_string()).or_insert(0) += 1;

			*Out.ByImplementation
				.entry(Row.Implementation.As_Str().to_string())
				.or_insert(0) += 1;

			*Out.ByVerification
				.entry(Row.Verification.As_Str().to_string())
				.or_insert(0) += 1;

			if !Row.Capability.is_empty() {
				*Out.ByCapability.entry(Row.Capability.clone()).or_insert(0) += 1;
			}

			if !Row.Family.is_empty() {
				*Out.ByFeature.entry(Row.Family.clone()).or_insert(0) += 1;
			}

			if Row.Implementation.Is_Disabled() {
				Out.Measure.Disabled += 1;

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
			Out.Measure.Support_Score =
				(Score_Sum as f64) / (Out.Enabled_Weight as f64);
		}

		Out.Measure.Coverage = format!(
			"rows={} enabled_weight={} disabled_weight={} missing_or_stub={}",
			Out.Total, Out.Enabled_Weight, Out.Disabled_Weight, Out.Missing_Or_Stub
		);

		Out
	}

	/// One-line human summary of the measurement.
	pub fn Summary(&self) -> String {
		format!(
			"surface-descriptor rows={} weight={} support={:.2} disabled={} missing_or_stub={}",
			self.Total,
			self.Measure.Weight,
			self.Measure.Support_Score,
			self.Measure.Disabled,
			self.Missing_Or_Stub
		)
	}
}
