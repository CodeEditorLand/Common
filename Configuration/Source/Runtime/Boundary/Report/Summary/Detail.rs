//! # Common::Boundary::Report::Summary::Detail: deterministic one-line detail with every count

impl super::ReportSummaryRow {

	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"{}; silent {}; plane {}",

			super::super::Detail_Prefix::Fn(
				self.Files_Scanned,

				self.Forbidden_Refs.len(),

				self.Research_Files.len(),

				self.Research_Deps.len(),

				self.Local_Ledgers.len(),

				self.Facades.len(),
			),

			self.Silent,

			self.Plane_Declared,
		)
	}
}
