//! # Common::Boundary::Report::Summary: product-plane boundary report

/// Product-plane boundary report.
#[derive(Clone, Debug, Default)]
pub struct ReportSummaryRow {
	/// Product source files scanned.
	pub Files_Scanned: usize,

	/// `file:line: token` rows where a code line references a forbidden token.
	pub Forbidden_Refs: Vec<String>,

	/// `Keys`/`Research` files found under `Configuration` or `Source`.
	pub Research_Files: Vec<String>,

	/// Forbidden dependency names declared in `Cargo.toml`.
	pub Research_Deps: Vec<String>,

	/// Local classification ledgers that must not live in the product plane;
	/// generated facts belong to Maintain-owned generated tables.
	pub Local_Ledgers: Vec<String>,

	/// Cross-plane `pub use` facade lines under `Configuration/Source` (none
	/// after `Rule::FacadeAllowed` filtering; local barrels are allowed).
	pub Facades: Vec<String>,

	/// Silent-null scan count over `Configuration/Source`.
	pub Silent: usize,

	/// Whether `README.md` declares the Product plane.
	pub Plane_Declared: bool,
}

/// Whether every product-plane boundary condition holds.
mod Passed;

/// Deterministic one-line detail with every count.
mod Detail;
