//! # Telemetry::Client::Tier: the tier that called Initialize
//!
//! Captured once at boot so every emitted event can be tagged with `$tier`
//! without the caller passing it down.
//!
//! Exports: `Static`.

use std::sync::OnceLock;

/// The `Tier` that called `Initialize`, captured for default `$component`
/// + `$tier` enrichment on every event.
pub static Static:OnceLock<crate::Telemetry::Tier::Enum> = OnceLock::new();
