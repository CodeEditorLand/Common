//! Sidecar boot. Idempotent: subsequent calls are no-ops because
//! `OnceLock::set` returns `Err`. Pass the `Tier` so every emitted
//! event is tagged correctly without per-call boilerplate.
//!
//! Usage:
//! ```ignore
//! use CommonLibrary::Telemetry::{Initialize, Tier};
//!
//! #[tokio::main]
//! async fn main() {
//!     Initialize::Fn(Tier::Enum::Air).await;
//!     // ... rest of sidecar boot ...
//! }
//! ```

use crate::Telemetry::{Capture, Client, Allowed, Tier};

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

	let Options = match posthog_rs::ClientOptionsBuilder::default()
		.api_key(Configuration.Key.clone())
		.host(Configuration.Host.clone())
		.build()
	{
		Ok(O) => O,

		Err(_) => return,
	};

	let PostHogClient = posthog_rs::client(Options).await;

	let _ = Client::Static.set(PostHogClient);

	Capture::Session::Fn();
}
