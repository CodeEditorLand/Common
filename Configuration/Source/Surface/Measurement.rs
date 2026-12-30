//! # Surface::Measurement: counts and weighted support score over SurfaceDescriptor rows

use std::collections::BTreeMap;

/// Aggregated counts and weighted support score over descriptor rows.
#[derive(Debug, Clone, PartialEq)]
pub struct Struct {
	/// Total typed member rows.
	pub Total:usize,

	/// Total weight.
	pub Weight:u64,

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

	/// Rows explicitly disabled by policy (reported separately from Missing/Stub).
	pub Disabled:usize,

	/// Rows whose implementation is Stub or Missing.
	pub Missing_Or_Stub:usize,

	/// Weighted support score (0..=100) over enabled rows; Disabled weight excluded.
	pub Support_Score:f64,

	/// Weight of enabled rows.
	pub Enabled_Weight:u64,

	/// Weight of disabled rows.
	pub Disabled_Weight:u64,
}

impl Struct {
	/// Counts every descriptor row by dimension and computes the weighted support score.
	pub fn Count(Rows:&[super::Descriptor::Struct]) -> Self {
		let mut Out = Self {
			Total:0,
			Weight:0,
			ByKind:BTreeMap::new(),
			ByPattern:BTreeMap::new(),
			ByFamily:BTreeMap::new(),
			ByOwner:BTreeMap::new(),
			ByState:BTreeMap::new(),
			ByImplementation:BTreeMap::new(),
			ByVerification:BTreeMap::new(),
			ByCapability:BTreeMap::new(),
			ByFeature:BTreeMap::new(),
			Disabled:0,
			Missing_Or_Stub:0,
			Support_Score:0.0,
			Enabled_Weight:0,
			Disabled_Weight:0,
		};

		let mut Score_Sum:u128 = 0;

		for Row in Rows {
			Out.Total += 1;

			Out.Weight += u64::from(Row.Weight);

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
				Out.Disabled += 1;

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
			Out.Support_Score =
				(Score_Sum as f64) / (Out.Enabled_Weight as f64);
		}

		Out
	}

	/// One-line human summary of the measurement.
	pub fn Summary(&self) -> String {
		format!(
			"surface-descriptor rows={} weight={} support={:.2} disabled={} missing_or_stub={}",
			self.Total, self.Weight, self.Support_Score, self.Disabled, self.Missing_Or_Stub
		)
	}
}
