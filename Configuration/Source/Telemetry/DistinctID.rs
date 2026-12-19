//! # Telemetry::DistinctID: the stable dev distinct ID
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns the configured `Brand` when it is non-empty,
//!   otherwise `land-dev-{USER}` from `USER` or `USERNAME`, otherwise
//!   `land-dev-unknown`.
//! - `MUST NOT` derive the ID from a process id or a clock: only the cached
//!   `Brand` and the two environment variables are read.
//!
//! ## Limits
//!
//! - Does not fail when `USER` and `USERNAME` are both missing: the fallback
//!   is the literal `unknown` (mechanism: `unwrap_or_else`).
//! - Does not hash, persist or anonymise the ID: the `Brand` or the user name
//!   is used verbatim.
//!
//! Because: one dev run merges into a single PostHog person across every
//! sidecar, mirroring Mountain's `Binary/Build/PostHogPlugin/DistinctID`.

use crate::Telemetry::Allowed;

/// Generates a stable distinct ID for the current session.
/// Uses the `Brand` from cached configuration if non-empty, otherwise
/// falls back to `land-dev-{USER}` derived from the `USER` or `USERNAME`
/// environment variable.
pub fn Fn() -> String {
	let Brand = &Allowed::Cached::Fn().Brand;

	if !Brand.is_empty() {
		return Brand.clone();
	}

	let User = std::env::var("USER")
		.or_else(|_| std::env::var("USERNAME"))
		.unwrap_or_else(|_| "unknown".to_string());

	format!("land-dev-{}", User)
}
