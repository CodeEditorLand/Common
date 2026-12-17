//! # Telemetry::Initialize: sidecar boot
//!
//! ## What this is
//!
//! Sidecar telemetry boot: captures the `Tier`, builds the PostHog client
//! from the cached configuration and emits the session-start event. Idempotent
//! because `OnceLock::set` rejects a second write.
//!
//! ## What it refuses
//!
//! - Disabled telemetry: returns early when `Allowed::PostHog::Fn()` is false.
//! - A client that fails to build: returns without emitting rather than
//!   panicking.

use crate::Telemetry::{Allowed, Capture, Client, Tier};

/// Initializes the telemetry infrastructure for a given sidecar tier.
/// Sets the tier, creates the PostHog client, and emits a session-start
/// event. Idempotent - subsequent calls are no-ops.
///
/// # Parameters
/// * `Tier` - The `Tier` variant identifying the calling sidecar.
pub async fn Fn(Tier:Tier::Enum) {
	let _ = Client::Tier::Static.set(Tier);

	if !Allowed::PostHog::Fn() {
		return;
	}

	let Configuration = Allowed::Cached::Fn();

	let Options = Backplane::Recover! {
		Result: posthog_rs::ClientOptionsBuilder::default()
			.api_key(Configuration.Key.clone())
			.host(Configuration.Host.clone())
			.build(),

		Miss: return,
	};

	let PostHogClient = posthog_rs::client(Options).await;

	let _ = Client::Static.set(PostHogClient);

	Capture::Session::Fn();
}
