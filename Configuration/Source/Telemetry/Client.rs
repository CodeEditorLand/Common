//! # Telemetry::Client: the process-wide PostHog client
//!
//! ## What this is
//!
//! The process-wide PostHog client in a `OnceLock`, populated once by
//! `Initialize::Fn` and read by every `Capture::*::Fn`; sidecars share one
//! client per process, like Mountain's `Binary/Build/PostHogPlugin/Client`.
//!
//! ## What it refuses
//!
//! - A second initialisation: `OnceLock` accepts the first client only; a
//!   later `Initialize` does not replace it.

use std::sync::OnceLock;

/// The global PostHog client instance, initialized by `Initialize::Fn`.
pub static Static:OnceLock<posthog_rs::Client> = OnceLock::new();

/// The tier that called `Initialize`, captured for default `$component` and
/// `$tier` enrichment on every event.
pub mod Tier;
