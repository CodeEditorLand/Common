//! # Common::Test::Boundary: product-plane boundary gate tests
//!
//! ## Contract
//!
//! - `Common::Boundary_Tests!(Common)`: the shared boundary gate tests from
//!   `Common::Boundary` (`Scan::Scan_Text::Fn`, `Scan::Deps_Of::Fn`,
//!   `Scan::Facades_Of::Fn`, `Report::Fn`, `Check::Fn`).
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

#[path = "Boundary/Token_Exceptions_Allow_Only_The_Product_Owned_Writer.rs"]
mod Token_Exceptions_Allow_Only_The_Product_Owned_Writer;
