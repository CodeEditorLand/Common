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
//!   Mountain's `Route::Table`, Vine's `Route::Table`, Water's
//!   `Policy::Surface::RouteRecord::Constants` and Maintain's
//!   `Build::Resolution::Route::Parse` re-export or parse these files instead
//!   of maintaining parallel copies.
//!
//! ## Limits
//!
//! - Data only: resolution, validation and policy selection stay in Mountain,
//!   Vine and Water; this module does not read the environment or build a
//!   `Record`.
//!
//! Because: route profiles, presets and overlays were mirrored by hand in
//! Mountain, Vine and Water; one Common owner removes the drift surface.

/// `.env.Land.*` overlay names and their implied route preset.
pub mod Overlays;

/// Named build-route presets.
pub mod Presets;

/// Build profile -> route preset rows.
pub mod Profiles;
