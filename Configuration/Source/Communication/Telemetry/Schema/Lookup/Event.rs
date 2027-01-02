//! # Telemetry::Schema::Lookup::Event: resolve one exact or templated event id to its authored row

/// Resolve one exact or templated event id to its authored row.
pub fn Fn(ID: &str) -> Option<&'static Event> {
	for Each in EVENTS {
		if !Each.ID.contains('{') && Each.ID == ID {
			return Some(Each);
		}
	}

	if ID.ends_with(":error") && ID.starts_with("land:mountain:ipc:") {
		if IsCommand::Fn(
			ID.trim_start_matches("land:mountain:ipc:")
				.trim_end_matches(":error"),
		) {
			return EVENTS.iter().find(|Each| Each.Variant == "MountainIPC");
		}
	}

	for Each in EVENTS {
		if Each.ID == "land:{tier}:session:start"
			|| Each.ID == "land:{tier}:error"
		{
			let Suffix = if Each.ID.ends_with("session:start") {
				":session:start"
			} else {
				":error"
			};

			if let Some(Tier) = ID
				.strip_prefix("land:")
				.and_then(|Rest| Rest.strip_suffix(Suffix))
			{
				if TIERS.contains(&Tier) {
					return Some(Each);
				}
			}
		}

		if Each.Variant == "MountainIPC" {
			if let Some(Command) = ID.strip_prefix("land:mountain:ipc:") {
				if !Command.ends_with(":error") && IsCommand::Fn(Command) {
					return Some(Each);
				}
			}
		}
	}

	None
}

use super::IsCommand;
use super::super::Row::Event::Struct as Event;
use super::super::Row::Event::Table::Const as EVENTS;
use super::super::Vocabulary::Tier::Const as TIERS;
