//! # Route: the one authored build-route record table owner
//!
//! ## Contract
//!
//! - `Routes::Const`: the 52 numbered route rows (`R1`-`R50` plus the two `R24`
//!   variants) with dimensions, typed `Axes`, closed policy, status, title and
//!   notes; `Routes::Named_Rows`: the 35 named route rows (23 presets + 12
//!   aliases) with closed policies; `Routes::Extra_Presets`: `Legacy` and
//!   `Offline` (the two Wind presets `Presets::Const` omits). `Routes::Rows()`
//!   returns all 87 `(Name, Policy)` rows in canonical order; `Routes::Find`,
//!   `Find_Named`, `Find_Extra_Preset`, `Policy_Of`, `Shape_Of`,
//!   `Preset_Shape`, `All_Presets` (25 presets) and `Validate` are the one
//!   accessor surface.
//! - `Routes::Representative`: the representative Wind route id for each of the
//!   23 route presets; `Representative_Of` resolves one (unknown names fall
//!   back to `R3`).
//! - `Presets::Const`: the 23 named route presets (`Name`, `Shell`,
//!   `Workbench`, `ExtensionHost`, `Transport`, `Compile`).
//! - `Profiles::Const`: the 48 build profile -> route preset rows (39 original
//!   plus the 9 configured Wind profiles folded from Maintain's retired
//!   `EXTRA_PROFILES` mirror).
//! - `Overlays::Const`: the 17 `.env.Land.*` overlay rows: implied route preset
//!   (`None` for tier-only overlays that leave the route unchanged) plus the
//!   `Flavor`, `ProductFlavor` and `Tiers` delta columns Wind projects.
//! - `MUST` keep these literal tuple tables as the single authored source:
//!   Mountain's route lookups (`Route::Lookup::{Preset, Profile_Route,
//!   Overlay_Route}`), Vine's `Route::Table::{Profiles, Overlays}` views and
//!   Maintain's `Build::Resolution::Route::Parse`,
//!   `Derive::Transport::Extract::Entry::CommonRoute` and
//!   `Implementation::Derive::Fn` read or re-export these files instead of
//!   maintaining parallel copies.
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
