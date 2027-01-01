//! # Common::Value::Converter::Kind: the field value kinds
//!
//! ## Contract
//!
//! - `ConverterKindEnum`: the closed set of field kinds the generator renders:
//!   numbers, text, booleans, opaque JSON, their optional forms, a nested range
//!   and a URL.
//! - `Is_Optional()`: whether the DTO field is an `Option` and is omitted when
//!   absent.
//! - `Is_Numeric()`: whether a coordinate or severity transform is allowed.
//!
//! ## Limits
//!
//! - A kind describes the DTO side; the source side is read through the table's
//!   field paths and coerced by the generated converter.

/// The DTO value kind of one converted field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConverterKindEnum {
	/// An unsigned integer (`u32`).
	Number,

	/// A UTF-8 string.
	Text,

	/// A boolean.
	Boolean,

	/// An opaque JSON value.
	Opaque,

	/// An optional UTF-8 string.
	OptionalText,

	/// An optional boolean.
	OptionalBoolean,

	/// An optional unsigned integer.
	OptionalNumber,

	/// An optional opaque JSON value.
	OptionalOpaque,

	/// An optional `Record<string, JSON>` map.
	OptionalRecord,

	/// An optional list of unsigned integers.
	OptionalNumberList,

	/// A nested range DTO converted through the `Range` family.
	Range,

	/// A URL string (the DTO owns `url::Url`).
	Url,
}

impl ConverterKindEnum {
	/// Whether the DTO field is an `Option`.
	pub fn Is_Optional(&self) -> bool {
		matches!(
			self,
			ConverterKindEnum::OptionalText
				| ConverterKindEnum::OptionalBoolean
				| ConverterKindEnum::OptionalNumber
				| ConverterKindEnum::OptionalOpaque
				| ConverterKindEnum::OptionalRecord
				| ConverterKindEnum::OptionalNumberList
		)
	}

	/// Whether a coordinate or severity transform is allowed on this kind.
	pub fn Is_Numeric(&self) -> bool {
		matches!(
			self,
			ConverterKindEnum::Number | ConverterKindEnum::OptionalNumber
		)
	}
}
