//! # Telemetry::Client: the process-wide PostHog client
//!
//! ## Contract
//!
//! - `Static`: the process-wide `posthog_rs::Client`, populated once by
//!   `Initialize::Fn` and read by every `Capture::*Fn`.
//! - `TierStatic`: the `Tier::Enum` captured at boot by `Initialize::Fn`, so
//!   every emitted event is tagged with `$component` and `$tier`.
//! - `MUST` keep the first value written to each `OnceLock` (mechanism:
//!   `OnceLock::set` rejects a second write).
//!
//! ## Limits
//!
//! - Does not initialize itself: both statics read `None` until
//!   `Initialize::Fn` writes them.
//! - A later `Initialize` call does not replace the client or the tier.
//!
//! Because: sidecars share one client and one tier per process, the runtime
//! counterpart of Mountain's `Binary/Build/PostHogPlugin/Client`.

use std::sync::OnceLock;

/// The global PostHog client instance, initialized by `Initialize::Fn`.
pub static Static:OnceLock<posthog_rs::Client> = OnceLock::new();

/// The `Tier` that called `Initialize`, captured for default `$component`
/// + `$tier` enrichment on every event.
pub static TierStatic:OnceLock<crate::Telemetry::Tier::Enum> = OnceLock::new();
