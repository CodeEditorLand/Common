//! # Common::Value::Converter::Validate: the value-converter table checks
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), String>`: refuses duplicate family names, empty fields
//!   or paths, a Rust row without a DTO contract, a non-Rust row with one,
//!   transforms on non-numeric kinds, a severity transform outside a numeric
//!   field and a default that collides with a mapped DTO field.
//! - `MUST` refuse rather than repair; the table is authored and a finding is
//!   fixed at the owner (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Checks the table shape only; upstream member existence and DTO field
//!   existence are checked by `Maintain Codegen ValueConverters`.

/// Validate the authored value-converter table.
pub fn Fn() -> Result<(), String> {

	let mut Seen:Vec<&str> = Vec::new();

	for Row in Table::Rows {
		if Row.Family.is_empty()

			|| Row.Upstream.is_empty()

			|| Row.Source.is_empty()

			|| Row.DTO_Type.is_empty()

		{
			return Err(format!(
				"value converter row `{}` has an empty name, upstream, source or DTO type",

				Row.Family
			));
		}

		if Seen.contains(&Row.Family) {
			return Err(format!(
				"value converter family `{}` repeats",

				Row.Family
			));
		}

		Seen.push(Row.Family);

		if Row.Fields.is_empty() {
			return Err(format!(
				"value converter family `{}` has no fields",

				Row.Family
			));
		}

		if Row.Rust && (Row.DTO_Family.is_empty() || Row.DTO_Key.is_empty()) {
			return Err(format!(
				"value converter family `{}` has a Rust converter without a DTO family and key",

				Row.Family
			));
		}

		if !Row.Rust && Row.DTO_Type != "SelectionWire" {
			return Err(format!(
				"value converter family `{}` has no Rust converter and is not a wire-only family",

				Row.Family
			));
		}

		let mut Severity_Seen = false;

		let mut Mapped:Vec<&str> = Vec::new();

		for Field in Row.Fields {
			for (Label, Path) in [
				("upstream", Field.Upstream),

				("wire", Field.Wire),

				("DTO", Field.DTO),
			] {
				if Path.is_empty() {
					return Err(format!(
						"value converter family `{}` has an empty {Label} field path",

						Row.Family
					));
				}

				if Path.split('.').any(|Segment| Segment.is_empty()) {
					return Err(format!(
						"value converter family `{}` has an empty segment in {Label} path `{Path}`",

						Row.Family
					));
				}
			}

			if Mapped.contains(&Field.DTO) {
				return Err(format!(
					"value converter family `{}` maps DTO field `{}` twice",

					Row.Family, Field.DTO
				));
			}

			Mapped.push(Field.DTO);

			if !Field.Kind.Is_Numeric()

				&& (Field.Transform != Transform::ConverterTransform::Identity
					|| Field.Wire_Transform != Transform::ConverterTransform::Identity)

			{
				return Err(format!(
					"value converter family `{}` field `{}` has a transform on a non-numeric kind",

					Row.Family, Field.DTO
				));
			}

			if Field.Transform == Transform::ConverterTransform::Severity
				|| Field.Wire_Transform == Transform::ConverterTransform::Severity
			{
				if !Field.Kind.Is_Numeric() {
					return Err(format!(
						"value converter family `{}` field `{}` has a severity transform on a non-numeric kind",

						Row.Family, Field.DTO
					));
				}

				if Severity_Seen {
					return Err(format!(
						"value converter family `{}` has more than one severity field",

						Row.Family
					));
				}

				Severity_Seen = true;
			}
		}

		for (Name, Wire, Default) in Row.Defaults {
			if Name.is_empty() || Wire.is_empty() || Default.is_empty() {
				return Err(format!(
					"value converter family `{}` has an empty default",

					Row.Family
				));
			}

			if Mapped.contains(Name) {
				return Err(format!(
					"value converter family `{}` defaults mapped DTO field `{Name}`",

					Row.Family
				));
			}
		}
	}

	Ok(())
}

use super::{Table, Transform};
