//! # Telemetry::Capture::Event: emit a named PostHog event
//!
//! ## What this is
//!
//! Captures a named PostHog event stamped with the standard Land identity
//! properties (`$app`, `$app_version`, `$build_mode`, `$component`, `$tier`,
//! `$lib`) plus caller properties, so dashboards pivot by tier without caller
//! changes.
//!
//! ## What it refuses
//!
//! - Disabled telemetry or an uninitialised client: returns early as a no-op; a
//!   missing tier falls back to `common`.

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
