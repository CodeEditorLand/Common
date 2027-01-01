//! # Common::Boundary::Report::Summary::Passed: whether every product-plane boundary condition holds

impl super::ReportSummaryRow {

	/// Whether every product-plane boundary condition holds.
	pub fn Passed(&self) -> bool {
		super::super::Passed_Base::Fn(
			&self.Forbidden_Refs,

			&self.Research_Files,

			&self.Research_Deps,

			&self.Local_Ledgers,

			&self.Facades,

			self.Silent,

			self.Plane_Declared,
		)
	}
}
