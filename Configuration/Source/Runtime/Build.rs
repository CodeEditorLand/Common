//! # Build: bundler-facing build metadata shared across Elements
//!
//! ## Contract
//!
//! - Declares `Define`, the table of build-time defines that Wind, Sky and
//!   Cocoon all substitute.
//! - `MUST` keep `Define::Table` and
//!   `Element/Wind/Source/Configuration/Defines.ts` in step; the mirror is
//!   generated from `Define::Table` by Maintain Codegen Sync and
//!   freshness-checked by the build (no source-text drift test).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Build::Define` owns the table
//!   and the three derivation kinds.
//! - Does not mirror the table itself: `Maintain Codegen Sync` writes the
//!   TypeScript mirror and its `ResolveDefines` function.
//!
//! Because: three bundlers read the same defines, so one table in Common keeps
//! them from drifting.

/// The build-time define vocabulary the bundlers substitute.
pub mod Define;

/// The single Rust provider for the dev-only defines (`__DEV__`,
/// `__TRACK_DISPOSABLES__`).
pub mod Dev;

/// The single Rust provider for the `__INCREMENT__` cache-busting value.
pub mod Increment;
