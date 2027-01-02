//! # Telemetry::Schema::Provenance::Digest: FNV-1a 64-bit provenance digest over the canonical row text

/// FNV-1a 64-bit provenance digest over the canonical row text.
pub fn Fn() -> String {
	let mut Hash: u64 = 0xCBF29CE484222325;

	for Each in EVENTS {
		Feed::Fn(&mut Hash, Each.ID);

		Feed::Fn(&mut Hash, Each.Variant);

		Feed::Fn(&mut Hash, Each.Kind.AsStr());

		Feed::Fn(&mut Hash, Each.Severity.AsStr());

		Feed::Fn(&mut Hash, Each.Privacy.AsStr());

		Feed::Fn(&mut Hash, Each.OTelName);

		Feed::Fn(&mut Hash, Each.OneDSName);

		for Prop in Each.Properties {
			Feed::Fn(&mut Hash, Prop.Key);

			Feed::Fn(&mut Hash, Prop.Type.AsStr());

			Feed::Fn(
				&mut Hash,
				if Prop.Required { "required" } else { "optional" },
			);

			Feed::Fn(&mut Hash, Prop.Privacy.AsStr());

			Feed::Fn(&mut Hash, Prop.OTelAttribute);

			Feed::Fn(&mut Hash, Prop.OneDSKey);
		}
	}

	for ID in MARKS {
		Feed::Fn(&mut Hash, ID);

		for Prop in MarkProperties::Fn(ID) {
			Feed::Fn(&mut Hash, Prop.Key);

			Feed::Fn(&mut Hash, Prop.Type.AsStr());
		}
	}

	format!("{:016x}", Hash)
}

use super::Feed;
use super::super::Mark::Properties as MarkProperties;
use super::super::Mark::Table::Const as MARKS;
use super::super::Row::Event::Table::Const as EVENTS;
