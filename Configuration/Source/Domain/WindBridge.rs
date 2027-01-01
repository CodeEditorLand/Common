//! # WindBridge: the Wind bridge tile and redirect schema owners
//!
//! ## Contract
//!
//! - `Tiles::WindBridgeTileSchema` owns the 19 authored Wind bridge tile rows
//!   (`Surface`, `Method`, `Kind`, `Path`, `Evidence`) as Container/Notice
//!   instances.
//! - `Redirects::WindBridgeRedirectSchema` owns the 23 authored
//!   swallowed-method redirect rows (`Pattern`, `Target`, `Kind`, `Transport`,
//!   `Argument`) as Container/Notice instances.
//! - `MUST` stay the single owner of the Wind bridge tile and redirect rows:
//!   Maintain Codegen WindBridge renders
//!   `Element/Wind/Source/Registry/Tiles/Generated/WindTiles.ts` and
//!   `Element/Wind/Source/Shim/Generated/ServiceRedirects.ts` from these rows;
//!   Wind authors no hand table.
//!
//! ## Limits
//!
//! - Data only: registry lookups stay in Wind and invocation mechanics stay in
//!   `Wind/Source/Shim/ServiceRedirects.ts`; rendering stays in Maintain.

/// The Wind swallowed-method redirect schema and its 23 instances.
pub mod Redirects;

/// The Wind bridge tile schema and its 19 instances.
pub mod Tiles;
