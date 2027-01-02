//! # Telemetry::Schema::Validate::Properties: validate a property set against a declared property table

/// Validate a property set against a declared property table.
pub fn Fn(
	Declared: &[Property],

	Properties: &[(&str, &str)],
) -> Result<(), Refusal> {
	for (Key, Value) in Properties {
		let Some(Prop) = Declared.iter().find(|Each| Each.Key == *Key) else {
			return Err(Refusal::UnknownProperty);
		};

		match Prop.Type {
			PropertyType::String => {},

			PropertyType::Integer => {
				if Value.parse::<i64>().is_err() {
					return Err(Refusal::InvalidPropertyValue);
				}
			},

			PropertyType::Boolean => {
				if *Value != "true" && *Value != "false" {
					return Err(Refusal::InvalidPropertyValue);
				}
			},
		}
	}

	for Prop in Declared {
		if Prop.Required && !Properties.iter().any(|(Key, _)| *Key == Prop.Key)
		{
			return Err(Refusal::MissingProperty);
		}
	}

	Ok(())
}

use super::super::Row::Property::Struct as Property;
use super::super::Vocabulary::PropertyType::Enum as PropertyType;
use super::super::Vocabulary::Refusal::Enum as Refusal;
