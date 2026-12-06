//! # Telemetry::Client: the process-wide PostHog client
//!
//! Populated once by `Initialize::Fn`; every `Capture::*::Fn` reads through
//! this static. Sidecars share one client per process, like Mountain's
//! `Binary/Build/PostHogPlugin/Client`.
//!
//! Exports: `Static`.

use std::sync::OnceLock;

/// The global PostHog client instance, initialized by `Initialize::Fn`.
pub static Static:OnceLock<posthog_rs::Client> = OnceLock::new();

/// The tier that called `Initialize`, captured for default `$component` and
/// `$tier` enrichment on every event.
pub mod Tier;
