//! # Route: the one authored build-route record table owner
//!
//! ## Contract
//!
//! - `Presets::Const`: the 23 named route presets (`Name`, `Shell`,
//!   `Workbench`, `ExtensionHost`, `Transport`, `Compile`).
//! - `Profiles::Const`: the 39 build profile -> route preset rows.
//! - `Overlays::Const`: the 13 `.env.Land.*` overlay -> implied route rows
//!   (`None` for tier-only overlays that leave the route unchanged).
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
