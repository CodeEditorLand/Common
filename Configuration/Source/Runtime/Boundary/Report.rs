//! # Common::Boundary::Report: product-plane boundary report

/// Product-plane boundary report.
pub mod Summary;

/// Whether the shared boundary conditions hold.
pub mod Passed_Base;

/// The shared detail prefix counts.
pub mod Detail_Prefix;

/// Build the boundary report with an optional silent-null scan.
pub mod With;

/// Builds the boundary report for `Root`, running the silent-null scan.
///
/// # Errors
///
/// Returns an error when `Cargo.toml` or `README.md` is unreadable or a source
/// file cannot be read or scanned.
pub fn Fn(Root:&Path) -> Result<Summary::ReportSummaryRow, String> {

	With::Fn(Root, true)
}

use std::path::Path;
