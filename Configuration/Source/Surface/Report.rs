//! # Surface::Report: closure progress by gap kind, owner and pattern
//!
//! ## Contract
//!
//! - `Struct::Of(Rows)` counts every row once: `Closed` (verified), `Disabled`
//!   (explicit owned disable, reported separately) or `Gaps` (open capability
//!   gaps). `Closed + Disabled + Gaps == Total`.
//! - `ByGapKind`, `ByOwner` and `ByPattern` count only open gaps, so the report
//!   names exactly who still owns closure work for which pattern.
//! - `Support_Score` and `Missing_Or_Stub` come from the shared
//!   `Surface::Measurement::Struct::Count`; no metric is re-derived here.
//! - `Closure_Percent` is `Closed / Total * 100` (0 when there are no rows);
//!   `Summary` is the one-line human projection.
//!
//! ## Limits
//!
//! - Pure aggregation; it does not validate rows or write reports.

/// Aggregated closure progress over descriptor rows.
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceReportRow {
	/// Total descriptor rows.
	pub Total: usize,

	/// Rows with no open gap and no disable decision (verified).
	pub Closed: usize,

	/// Explicit owned disable decisions (`Implementation::Disabled`).
	pub Disabled: usize,

	/// Rows with an open capability gap.
	pub Gaps: usize,

	/// Open gaps by derived gap-kind label.
	pub ByGapKind: BTreeMap<String, usize>,

	/// Open gaps by owner label.
	pub ByOwner: BTreeMap<String, usize>,

	/// Open gaps by pattern label.
	pub ByPattern: BTreeMap<String, usize>,

	/// Weighted support score from `Surface::Measurement` (0..=100).
	pub Support_Score: f64,

	/// Rows whose implementation is `Stub` or `Missing` (disabled excluded).
	pub Missing_Or_Stub: usize,
}

impl SurfaceReportRow {
	/// Aggregates closure progress over the descriptor rows.
	pub fn Of(Rows: &[Descriptor::Struct]) -> Self {
		let Measured = Measurement::Struct::Count(Rows);

		Self::Of_Bodies(
			Rows.len(),
			Measured.Support_Score.Value(),
			Measured.Missing_Or_Stub,
			Rows.iter(),
		)
	}

	/// Aggregates closure progress over canonical `Notice<SurfaceKind>` rows
	/// without cloning bodies.
	pub fn Of_Notices(Rows: &[crate::Notice::SurfaceDescriptor]) -> Self {
		let Measured = Measurement::Struct::Count_Notices(Rows);

		Self::Of_Bodies(
			Rows.len(),
			Measured.Support_Score.Value(),
			Measured.Missing_Or_Stub,
			Rows.iter().map(|Each| &Each.Body),
		)
	}

	fn Of_Bodies<'a, I: IntoIterator<Item = &'a Descriptor::Struct>>(
		Total: usize,

		Support_Score: f64,

		Missing_Or_Stub: usize,

		Rows: I,
	) -> Self {
		let mut Out = Self {
			Total,

			Closed: 0,

			Disabled: 0,

			Gaps: 0,

			ByGapKind: BTreeMap::new(),

			ByOwner: BTreeMap::new(),

			ByPattern: BTreeMap::new(),

			Support_Score,

			Missing_Or_Stub,
		};

		for Row in Rows {
			if Plan::Is_Disabled(Row) {
				Out.Disabled += 1;

				continue;
			}

			match Plan::Of(Row) {
				Some(Gap) => {
					Out.Gaps += 1;

					*Out.ByGapKind
						.entry(Gap.Kind.As_Str().to_string())
						.or_insert(0) += 1;

					*Out.ByOwner.entry(Row.Owner.clone()).or_insert(0) += 1;
					*Out.ByPattern
						.entry(Row.Pattern.As_Str().to_string())
						.or_insert(0) += 1;
				},

				None => Out.Closed += 1,
			}
		}

		Out
	}

	/// Closed ratio as the canonical Container progress ratio.
	pub fn Closure_Ratio(&self) -> crate::Notice::ContainerRatio {
		crate::Notice::ContainerRatio::Progress(
			crate::Notice::ContainerCount(self.Closed as u64),
			crate::Notice::ContainerCount(self.Total as u64),
		)
	}

	/// Percentage of rows that are closed (`Closed / Total * 100`).
	pub fn Closure_Percent(&self) -> f64 {
		if self.Total == 0 {
			0.0
		} else {
			(self.Closed as f64) * 100.0 / (self.Total as f64)
		}
	}

	/// One-line human summary of the closure progress.
	pub fn Summary(&self) -> String {
		format!(
			"notice-report rows={} closed={} disabled={} gaps={} closure={:.2}% support={:.2}",
			self.Total,
			self.Closed,
			self.Disabled,
			self.Gaps,
			self.Closure_Percent(),
			self.Support_Score
		)
	}
}

use std::collections::BTreeMap;

use crate::Surface::{Descriptor, Gap as Plan, Measurement};
