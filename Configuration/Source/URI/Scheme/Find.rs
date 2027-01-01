//! # Common::URI::Scheme::Find: resolve the registry row for a scheme
//!
//! ## Contract
//!
//! - `Exact(Scheme) -> Option<&'static Row>`: exact row for a lowercased
//!   scheme, or `None` for prefix/fallback schemes.
//! - `Fn(Scheme) -> &'static Row`: lowercases `Scheme`, tries exact rows, then
//!   prefix rows whose pattern before `*` is a prefix of the scheme, then the
//!   validated `Fallback` row.
//!
//! ## Limits
//!
//! - The table must have been validated (exactly one fallback row).

/// Exact row for `Scheme`, ignoring ASCII case.
pub fn Exact(Scheme: &str) -> Option<&'static Row> {
	let Lower = Scheme.to_ascii_lowercase();

	Table::Rows.iter().find(|Each| {
		Each.Match == Match::Exact && Each.Scheme == Lower.as_str()
	})
}

/// Resolves the row for `Scheme`, ignoring ASCII case.
pub fn Fn(Scheme: &str) -> &'static Row {
	let Lower = Scheme.to_ascii_lowercase();

	if let Some(Row) = Table::Rows.iter().find(|Each| {
		Each.Match == Match::Exact && Each.Scheme == Lower.as_str()
	}) {
		return Row;
	}

	if let Some(Row) = Table::Rows.iter().find(|Each| {
		Each.Match == Match::Prefix
			&& Each
				.Scheme
				.strip_suffix('*')
				.is_some_and(|Prefix| Lower.starts_with(Prefix))
	}) {
		return Row;
	}

	Table::Rows
		.iter()
		.find(|Each| Each.Match == Match::Fallback)
		.expect("validated URI-scheme table has a fallback row")
}

use super::{
	Row::{Match, Row},
	Table,
};
