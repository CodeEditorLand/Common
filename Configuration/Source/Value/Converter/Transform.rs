//! # Common::Value::Converter::Transform: the numeric and severity transforms
//!
//! ## Contract
//!
//! - `ConverterTransform`: `Identity` copies a value, `AddOne`/`SubtractOne`
//!   move between a zero-based and a one-based coordinate, and `Severity` maps
//!   the upstream `DiagnosticSeverity` (`Error=0` .. `Hint=3`) to the
//!   `IMarkerData` severity (`8`, `4`, `2`, `1`).
//! - `Delta() -> i8`: the DTO-minus-source offset for coordinate transforms.
//! - `MUST` refuse an unknown severity instead of guessing a default
//!   (mechanism: `Option` return in the generated converters).
//!
//! ## Limits
//!
//! - Transforms apply to numbers only; text, boolean and opaque fields use
//!   `Identity`.

/// The transform applied to one converted field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConverterTransform {
	/// Copy the value unchanged.
	Identity,

	/// The DTO value is the source value plus one.
	AddOne,

	/// The DTO value is the source value minus one.
	SubtractOne,

	/// Map the upstream `DiagnosticSeverity` to the `IMarkerData` severity.
	Severity,
}

impl ConverterTransform {
	/// The DTO-minus-source offset for a coordinate transform.
	pub fn Delta(&self) -> i8 {
		match self {
			ConverterTransform::AddOne => 1,

			ConverterTransform::SubtractOne => -1,

			_ => 0,
		}
	}

	/// Whether this transform expects a numeric field.
	pub fn Is_Numeric(&self) -> bool {
		matches!(
			self,
			ConverterTransform::Identity
				| ConverterTransform::AddOne
				| ConverterTransform::SubtractOne
				| ConverterTransform::Severity
		)
	}
}
