//! # Telemetry::Client: the process-wide PostHog client
//!
//! ## What this is
//!
//! The process-wide PostHog client in a `OnceLock`, populated once by
//! `Initialize::Fn` and read by every `Capture::*::Fn`; sidecars share one
//! client per process, like Mountain's `Binary/Build/PostHogPlugin/Client`.
//! Also holds `TierStatic`, the `Tier::Enum` captured once at boot when
//! `Initialize` runs, so every emitted event can be tagged with `$component`
//! and `$tier` without the caller passing it down.
//!
//! ## What it refuses
//!
//! - A second initialisation: `OnceLock` accepts the first client only; a later
//!   `Initialize` does not replace it.
//! - A second tier write: `TierStatic` accepts the first value only; a later
//!   `Initialize` does not overwrite the captured tier.

use std::sync::OnceLock;

/// The global PostHog client instance, initialized by `Initialize::Fn`.
pub static Static:OnceLock<posthog_rs::Client> = OnceLock::new();

/// The `Tier` that called `Initialize`, captured for default `$component`
/// + `$tier` enrichment on every event.
pub static TierStatic:OnceLock<crate::Telemetry::Tier::Enum> = OnceLock::new();
