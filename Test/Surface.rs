//! # Common::Test::Surface: surface identity and path round-trip tests
//!
//! ## Contract
//!
//! - `Identity_*` tests: `Common::Surface::Identity::Classify::Check::Fn`,
//!   `Classify::Classify::Fn` and `Classify::Valid::Fn` accept every grammar
//!   family, the constructors round-trip through `Check`, and malformed
//!   known-prefix ids refuse.
//! - `Path_*` tests: every builder round-trips through its `From*` extractor,
//!   paths outside the trees or without a `.rs` suffix are refused, and tile
//!   ids round-trip.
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

#[path = "Surface/Identity_Classifies_Known_Families.rs"]
mod Identity_Classifies_Known_Families;
#[path = "Surface/Identity_Checks_And_Validates.rs"]
mod Identity_Checks_And_Validates;
#[path = "Surface/Identity_Constructors_Round_Trip.rs"]
mod Identity_Constructors_Round_Trip;
#[path = "Surface/Path_Roots_Are_The_Single_Spelling.rs"]
mod Path_Roots_Are_The_Single_Spelling;
#[path = "Surface/Path_Builders_Spell_The_Trees.rs"]
mod Path_Builders_Spell_The_Trees;
#[path = "Surface/Path_Round_Trips_Every_Builder.rs"]
mod Path_Round_Trips_Every_Builder;
#[path = "Surface/Path_Refuses_Outside_And_Malformed_Files.rs"]
mod Path_Refuses_Outside_And_Malformed_Files;
