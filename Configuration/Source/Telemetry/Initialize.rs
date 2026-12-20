//! # Telemetry::Initialize: sidecar boot
//!
//! ## Contract
//!
//! - `Fn(Tier::Enum)`: stores `Tier` in `Client::TierStatic`, builds the
//!   PostHog client from `Allowed::Cached::Fn` when `Allowed::PostHog::Fn()` is
//!   `true`, stores it in `Client::Static` and emits the session-start event.
//! - `MUST NOT` emit when `Allowed::PostHog::Fn()` is `false` (mechanism: early
//!   `return`).
//! - Refuses a client that fails to build when `ClientOptionsBuilder::build`
//!   returns `Err` (mechanism: `Compositional::Recover!` returns early via
//!   `Miss`).
//!
//! ## Limits
//!
//! - Does not overwrite a stored tier or client: `OnceLock::set` rejects a
//!   second write and the result is discarded.
//! - Not idempotent across calls: when the gate is open and the build succeeds,
//!   every call emits another session-start event through
//!   `Capture::Session::Fn`.
//! - Does not retry or report a failed client build.

use crate::Telemetry::{Allowed, Capture, Client, Tier};

/// Initializes the telemetry infrastructure for a given sidecar tier.
///
/// Stores `Tier` in `Client::TierStatic`, builds the PostHog client from the
/// cached configuration when `Allowed::PostHog::Fn()` is `true`, stores it in
/// `Client::Static`, and emits the session-start event. A failed client build
/// returns without emitting; the tier is still stored.
pub async fn Fn(Tier:Tier::Enum) {
	let _ = Client::TierStatic.set(Tier);

	if !Allowed::PostHog::Fn() {
		return;
	}

	let Configuration = Allowed::Cached::Fn();

	let Options = Compositional::Recover! {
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
