//! # Common::Test::Boundary: product-plane boundary gate tests
//!
//! ## Contract
//!
//! - `Common::Boundary_Tests!(Common)`: the shared boundary gate tests from
//!   `Common::Boundary` (`Scan_Text`, `Deps_Of`, `Facades_Of`, `Report`,
//!   `Check`).
//! - `MUST` the live Common tree have no forbidden references, research files,
//!   forbidden dependencies, local ledgers or facades, `Silent == 0`,
//!   `Plane_Declared`, and `Check` passes with the exact counts.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.
//! - Common has no generated tree, so the gate does not read Water ledgers.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

Common::Boundary_Tests!(Common);

#[test]
fn Token_Exceptions_Allow_Only_The_Product_Owned_Writer() {
	assert!(Common::Boundary::Token_Allowed(
		"Configuration/Source/Schema.rs",
		"Schema.json"
	));

	assert!(!Common::Boundary::Token_Allowed(
		"Configuration/Source/Fact/VSCodeSchema.rs",
		"Schema.json"
	));

	assert!(!Common::Boundary::Token_Allowed(
		"Configuration/Source/Schema.rs",
		"Dictionary.json"
	));

	assert!(!Common::Boundary::Token_Allowed(
		"Configuration/Source/Schema.rs",
		"Keys.json"
	));
}
