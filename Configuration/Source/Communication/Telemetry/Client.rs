//! # Telemetry::Client: the process-wide telemetry tier
//!
//! ## Contract
//!
//! - `TierStatic`: the `Tier::Enum` captured at boot by `Initialize::Fn`, so
//!   every emitted span is tagged with its source tier.
//! - `MUST` keep the first value written to the `OnceLock` (mechanism:
//!   `OnceLock::set` rejects a second write).
//!
//! ## Limits
//!
//! - Does not initialize itself: the static reads `None` until `Initialize::Fn`
//!   writes it.
//! - A later `Initialize` call does not replace the tier.

/// The `Tier` that called `Initialize`, captured for default `component`
/// + `tier` enrichment on every span.
pub static TierStatic: OnceLock<crate::Telemetry::Tier::TelemetryTier> =
	OnceLock::new();

use std::sync::OnceLock;
