//! # Route: the one authored build-route record table owner
//!
//! ## Contract
//!
//! - `Routes::Const::Const`: the 52 numbered route rows (`R1`-`R50` plus the two `R24`
//!   variants) with dimensions, typed `Axes::Struct`, closed policy, status, title
//!   and notes. `Presets::Rows::Const: [Presets::Row::Struct; 37]` is the one
//!   authored route preset, alias and extra-preset table;
//!   `Presets::Const::Const: [Presets::Row::Struct; 23]`,
//!   `Routes::Named_Rows::Const: [Presets::Row::Struct; 35]`,
//!   `Routes::Extra_Presets::Const: [Presets::Row::Struct; 2]` and
//!   `Routes::Representative::Const: [(&str, &str); 23]` are derived views
//!   preserving `Routes::Rows::Fn()` order. `Routes::Rows::Fn()` returns all 87
//!   `(Name, Policy)` rows in canonical order; `Routes::Find::Fn`,
//!   `Find_Named::Fn`, `Find_Extra_Preset::Fn`, `Policy_Of::Fn`, `Shape_Of::Fn`,
//!   `Preset_Shape::Fn`, `All_Presets::Fn` (25 presets) and `Validate::Fn` are the
//!   one accessor surface. `Representative_Of::Fn` resolves one representative
//!   Wind route id (unknown names fall back to `R3`).
//! - `Profiles::Const`: the 47 build profile -> route preset rows (with the 9
//!   configured Wind profiles folded from Maintain's retired
//!   `EXTRA_PROFILES` mirror).
//! - `Overlays::Const`: the 18 `.env.Land.*` overlay rows (including `Reactor`):
//!   implied route preset (`None` for tier-only overlays that leave the route
//!   unchanged) plus the `Flavor`, `ProductFlavor` and `Tiers` delta columns
//!   Wind and Cocoon project.
//! - `Dimension::{Shell,Workbench,ExtensionHost,Transport,Compile}` are the closed
//!   route dimension families; `Dimensions` owns their canonical ordered lists.
//! - `MUST` keep `Routes::Const::Const` and `Presets::Rows::Const` as the single authored
//!   sources: Mountain route lookups, Vine `Route::Table::{Routes, Profiles,
//!   Overlays}`, Cocoon `RoutePolicies`/`ProfilePresets`/`Overlays`/
//!   `MountainPresets`, Wind route projections and Maintain's
//!   `Build::Resolution::Route::Parse`, `Derive::Transport::Extract::Entry::
//!   CommonRoute` read or re-export these owners instead of parallel copies.
//!
//! ## Limits
//!
//! - Data only: resolution and validation stay in Mountain, policy resolution
//!   stays in Vine, and parsing and derivation stay in Maintain; this module
//!   does not read the environment or build a `Record`.
//!
//! Because: route profiles, presets and overlays were mirrored by hand in
//! Mountain and Vine; one Common owner removes the drift surface.

/// The one route feature-gate and preset feature policy.
pub mod Gate;

/// The one host-adapter resolution policy.
pub mod Host;

/// `.env.Land.*` overlay names and their implied route preset.
pub mod Overlays;

/// Named build-route presets.
pub mod Presets;

/// Build profile -> route preset rows.
pub mod Profiles;

/// The one authored numbered-route, variant and named-route table.
pub mod Routes;

/// The closed route dimension enum families and their validator.
pub mod Dimension;

/// The canonical ordered route dimension lists and their validator.
pub mod Dimensions;

/// The canonical route environment key constants and default route.
pub mod Environment;

/// TypeScript route projections rendered from the canonical route table.
pub mod Project;
