//! # Common::Test::Surface: surface identity and path round-trip tests
//!
//! ## Contract
//!
//! - `Identity_*` tests: `Common::Surface::Identity::Classify::Check::Fn`, `Classify::Classify::Fn` and
//!   `Classify::Valid::Fn` accept every grammar family, the constructors round-trip through
//!   `Check`, and malformed known-prefix ids refuse.
//! - `Path_*` tests: every builder round-trips through its `From*` extractor,
//!   index files are refused where documented, and tile ids round-trip.
//! - `MUST` fail when a family classifies differently from its grammar or a
//!   builder/extractor pair drifts (mechanism: `assert_eq!`).
//!
//! ## Limits
//!
//! - Pure string tests: no filesystem access and no upstream symbol check.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

mod Identity_Classifies_Known_Families;
mod Identity_Checks_And_Validates;
mod Identity_Constructors_Round_Trip;
mod Path_Roots_Are_The_Single_Spelling;
mod Path_Builders_Spell_The_Trees;
mod Path_Round_Trips_Every_Builder;
mod Path_Refuses_Outside_And_Index_Files;
