//! # Telemetry::Capture::Event: emit a named PostHog event
//!
//! ## Contract
//!
//! - `Fn(EventName, Properties)`: sends `EventName` to the PostHog client with
//!   the six Land identity properties (`$app`, `$app_version`, `$build_mode`,
//!   `$component`, `$tier`, `$lib`) plus the caller's `Properties`.
//! - `MUST NOT` send when `Allowed::PostHog::Fn()` is `false` or
//!   `Client::Static` is unset (mechanism: early `return` and `let ... else`
//!   via `C!`).
//! - `MUST` fall back to the tier `common` when `Client::TierStatic` is unset
//!   (mechanism: `unwrap_or("common")`).
//!
//! ## Limits
//!
//! - The `$app`, `$app_version`, `$build_mode` and `$lib` values are fixed
//!   literals (`fiddee`, `0.0.1`, `debug`, `land-common-telemetry`), not read
//!   from the caller or `CARGO_PKG_VERSION`.
//! - Ignores a rejected property: the `insert_prop` return value is discarded,
//!   and so is `capture`'s.
//! - `Properties` values are strings only.

use crate::Telemetry::{Allowed, Client, DistinctID};

/// Captures a named PostHog event with standard Land identity properties.
///
/// Automatically stamps every event with `$app`, `$app_version`,
/// `$build_mode`, `$component`, `$tier`, and `$lib`. Respects the
/// `Allowed::PostHog::Fn()` gate - this is a no-op when telemetry is disabled.
///
/// # Parameters
/// * `EventName` - The name of the event to emit (e.g.,
///   `"land:echo:session:start"`).
/// * `Properties` - Optional key-value pairs of additional event properties.
pub fn Fn(EventName:&str, Properties:Option<Vec<(&str, &str)>>) {
	if !Allowed::PostHog::Fn() {
		return;
	}

	let C = C!(Let_Some(Client::Static.get(), C, {
		return;
	}));

	let TierStr =
		Client::TierStatic.get().map(|T| T.AsStr()).unwrap_or("common");

	let mut Event = posthog_rs::Event::new(EventName, &DistinctID::Fn());

	let _ = Event.insert_prop("$app", "fiddee");

	let _ = Event.insert_prop("$app_version", "0.0.1");

	let _ = Event.insert_prop("$build_mode", "debug");

	let _ = Event.insert_prop("$component", TierStr);

	let _ = Event.insert_prop("$tier", TierStr);

	let _ = Event.insert_prop("$lib", "land-common-telemetry");

	match Properties {
		Some(Props) => {
			for (Key, Value) in Props {
				let _ = Event.insert_prop(Key, Value);
			}
		},

		None => {},
	}

	let _ = C.capture(Event);
}
