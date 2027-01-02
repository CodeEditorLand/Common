//! # Route::Presets: the one typed route preset, alias and extra-preset row table
//!
//! ## Contract
//!
//! - `Rows::Const: [Row::Struct; 37]`: the one authored table of 23 route presets
//!   interleaved with 12 route aliases in `Routes::Rows::Fn()` order, followed by the
//!   two extra presets `Legacy` and `Offline` (`Kind::Enum::Preset`,
//!   `Kind::Enum::Alias`, `Kind::Enum::ExtraPreset`).
//! - Derived const views: `Const::Const: [Row::Struct; 23]` (preset rows),
//!   `Named_Rows::Const: [Row::Struct; 35]` (presets plus aliases, preserving
//!   `Routes::Rows::Fn()` order), `Extra_Presets::Const: [Row::Struct; 2]` and
//!   `Representative::Const: [(&str, &str); 23]`. No second literal preset,
//!   named, extra-preset or representative table lives in `Routes.rs`.
//! - `Row::Struct` carries typed dimensions, `Compile` atoms, typed
//!   `Routes::Axes::Struct`, closed `Routes::PolicyKind::Enum`, alias `Base` and
//!   the representative Wind route id. Alias rows leave dimensions, compile
//!   atoms and representative empty; extra-preset rows carry their dimensions and
//!   axes and no representative.
//! - `Validate::Fn() -> Result<(), String>` validates per-kind unique names,
//!   required preset/extra fields and alias bases.
//! - Private helper leaves `Empty`, `Preset_Rows`, `Named_Rows_Of`,
//!   `Extra_Presets_Of` and `Representative_Rows` exist only for the derived
//!   const views above; they are not public API.
//! - `MUST` remain the single authored source for `Routes::{Named_Rows,
//!   Extra_Presets, Representative, Find_Named, Find_Extra_Preset, Preset_Shape,
//!   All_Presets}`, `Maintain::Build::Resolution::Route::Parse`,
//!   `Derive::Transport::Extract::Entry::CommonRoute` and Mountain route lookup.
//!
//! ## Limits
//!
//! - Data only; route/policy validation stays in `Routes::Validate::Fn`, dimension
//!   membership in `Dimension::Validate`, and rendering in `Project`.
//!
//! Because: one typed row table removes the hand-maintained preset, named,
//! extra-preset and representative views while keeping every historical accessor
//! path stable.

/// Closed kind discriminator for one row in the unified route preset table.
pub mod Kind;

/// One route preset, route alias or extra preset row.
pub mod Row;

/// Private empty const seed used by the derived views.
mod Empty;

/// The one authored route preset, alias and extra-preset row table.
pub mod Rows;

/// The 23 preset rows in canonical table order.
pub mod Const;

/// The 35 named rows (presets and aliases) in `Routes::Rows::Fn()` order.
pub mod Named_Rows;

/// The two extra presets `Legacy` and `Offline`.
pub mod Extra_Presets;

/// The representative Wind route id for each of the 23 route presets.
pub mod Representative;

/// Private selector for the 23 preset rows.
mod Preset_Rows;

/// Private selector for the 35 named rows.
mod Named_Rows_Of;

/// Private selector for the two extra presets.
mod Extra_Presets_Of;

/// Private selector for the 23 representative route ids.
mod Representative_Rows;

/// Validation of the unified preset table.
pub mod Validate;
