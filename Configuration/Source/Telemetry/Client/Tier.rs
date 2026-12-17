//! # Telemetry::Client::Tier: the tier that called Initialize
//!
//! ## What this is
//!
//! The `Tier::Enum` captured once at boot when `Initialize` runs, so every
//! emitted event can be tagged with `$component` and `$tier` without the
//! caller passing it down.
//!
//! ## What it refuses
//!
//! - A second write: `OnceLock` accepts the first value only; a later
//!   `Initialize` does not overwrite the captured tier.

use std::sync::OnceLock;

/// The `Tier` that called `Initialize`, captured for default `$component`
/// + `$tier` enrichment on every event.
pub static Static:OnceLock<crate::Telemetry::Tier::Enum> = OnceLock::new();
