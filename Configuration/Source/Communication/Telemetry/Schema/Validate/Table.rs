//! # Telemetry::Schema::Validate::Table: validate the authored telemetry schema table

/// Validate the authored schema itself; the build script refuses to emit on
/// `Err`.
pub fn Fn() -> Result<(), &'static str> {
	let mut IDs: Vec<&'static str> = Vec::new();

	let mut Variants: Vec<String> = Vec::new();

	for Each in EVENTS {
		if Each.ID.is_empty()
			|| Each.Variant.is_empty()
			|| Each.OTelName.is_empty()
			|| Each.OneDSName.is_empty()
		{
			return Err(
				"telemetry schema row has an empty id, variant or mapping name",
			);
		}

		if IDs.contains(&Each.ID) {
			return Err("telemetry schema has a duplicate event id");
		}

		IDs.push(Each.ID);

		if Variants.contains(&Each.Variant.to_string()) {
			return Err("telemetry schema has a duplicate event variant");
		}

		Variants.push(Each.Variant.to_string());

		if Each.Kind == EventKind::Mark {
			return Err(
				"telemetry schema events must not use the synthetic mark kind",
			);
		}

		if Each.ErrorSuffix && !Each.ID.contains("{command}") {
			return Err(
				"only the command-templated event may carry an error suffix",
			);
		}

		if Each.ID.contains('{')
			&& !Each.ID.contains("{tier}")
			&& !Each.ID.contains("{command}")
		{
			return Err(
				"telemetry schema template uses an unknown placeholder",
			);
		}

		let mut Keys: Vec<&'static str> = Vec::new();

		for Prop in Each.Properties {
			if Prop.Key.is_empty()
				|| Prop.OTelAttribute.is_empty()
				|| Prop.OneDSKey.is_empty()
			{
				return Err(
					"telemetry schema property has an empty key or mapping",
				);
			}

			if Prop.Key.contains(' ')
				|| Prop.OTelAttribute.contains(' ')
				|| Prop.OneDSKey.contains(' ')
			{
				return Err(
					"telemetry schema property key or mapping contains whitespace",
				);
			}

			if Keys.contains(&Prop.Key) {
				return Err(
					"telemetry schema event has a duplicate property key",
				);
			}

			Keys.push(Prop.Key);
		}
	}

	for ID in MARKS {
		if !ID.starts_with("land:") {
			return Err("telemetry schema browser mark must start with land:");
		}

		if IDs.contains(ID) {
			return Err("telemetry schema has a duplicate event or mark id");
		}

		IDs.push(ID);

		let Variant = MarkVariant::Fn(ID);

		if Variants.contains(&Variant) {
			return Err("telemetry schema has a duplicate mark variant");
		}

		Variants.push(Variant);
	}

	Ok(())
}

use super::super::Mark::Table::Const as MARKS;
use super::super::Name::MarkVariant;
use super::super::Row::Event::Table::Const as EVENTS;
use super::super::Vocabulary::EventKind::Enum as EventKind;
