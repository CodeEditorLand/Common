//! # Common::Value::Converter: the authored value-type conversion table
//!
//! ## Contract
//!
//! - `Table::Rows`: one authored row per upstream value type, naming the pinned
//!   upstream source, the Land DTO contract path, the field paths on both sides
//!   and the transform each field needs.
//! - `Validate::Fn() -> Result<(), String>`: refuses duplicate family names,
//!   empty fields, invalid DTO/wire field names and transforms that do not fit
//!   the field kind.
//! - `MUST` keep this table the single owner of upstream-to-DTO field
//!   correspondence; generated Rust and TypeScript converters read it through
//!   `Maintain Codegen ValueConverters` (mechanism: one `Table`).
//!
//! ## Limits
//!
//! - The table carries field paths and transforms only; upstream declaration
//!   existence and DTO field existence are checked by the generator against the
//!   pinned upstream sources and the derived DTO project.

#[path = "Converter/Field.rs"]
pub mod Field;

#[path = "Converter/Kind.rs"]
pub mod Kind;

#[path = "Converter/Row.rs"]
pub mod Row;

#[path = "Converter/Table.rs"]
pub mod Table;

#[path = "Converter/Transform.rs"]
pub mod Transform;

#[path = "Converter/Validate.rs"]
pub mod Validate;

/// One resolved converter row by family name.
pub fn Row_Of(Family: &str) -> Option<&'static Row::ConverterRowRow> {
	Table::Rows.iter().find(|Each| Each.Family == Family)
}

#[cfg(test)]
mod Test {
	#[test]
	fn TableIsValid() { super::Validate::Fn().expect("value converter table"); }

	#[test]
	fn EveryRequiredFamilyIsPresent() {
		for Name in [
			"Position",
			"Range",
			"Selection",
			"Location",
			"TextEdit",
			"Diagnostic",
			"MarkdownString",
			"NotebookRange",
			"DebugThread",
			"DebugStackFrame",
		] {
			assert!(
				super::Row_Of(Name).is_some(),
				"missing converter family {Name}"
			);
		}
	}

	#[test]
	fn PositionTransformsDifferBetweenWireAndUpstream() {
		let Position = super::Row_Of("Position").expect("Position row");

		let Line = Position
			.Fields
			.iter()
			.find(|Each| Each.DTO == "LineNumber")
			.expect("LineNumber field");

		assert_eq!(
			Line.Transform,
			super::Transform::ConverterTransform::Identity
		);

		assert_eq!(
			Line.Wire_Transform,
			super::Transform::ConverterTransform::SubtractOne
		);
	}

	use super::Table;
}
