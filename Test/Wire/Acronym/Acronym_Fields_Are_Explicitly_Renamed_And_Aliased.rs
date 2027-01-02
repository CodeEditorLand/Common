//! # Common::Test::Wire::Acronym::Acronym_Fields_Are_Explicitly_Renamed_And_Aliased: every acronym-named field in the audited DTO sources carries an explicit `#[serde(rename = "<camelCase>", ...)]` with the expected wire spelling and an `alias
//!
//! ## Contract
//!
//! - Every acronym-named field in the audited DTO sources carries an explicit
//!   `#[serde(rename = "<camelCase>", ...)]` with the expected wire spelling
//!   and an `alias = "..."` for the legacy spelling; the scan MUST see at least
//!   20 fields so a missing file cannot pass vacuously.

#[test]
fn Fn() {
	let (Scanned, Violations) = Acronym_Fields();

	assert!(
		Violations.is_empty(),
		"acronym DTO fields missing an explicit rename+alias:\n{}",
		Violations.join("\n")
	);

	assert!(
		Scanned >= 20,
		"expected at least 20 audited acronym fields, scanned {Scanned}"
	);
}

use crate::Support::Acronym_Fields::Fn as Acronym_Fields;
