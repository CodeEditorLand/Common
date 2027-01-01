//! # Common::Value::Converter::Row: one value-type converter family
//!
//! ## Contract
//!
//! - `ConverterRowRow`: one upstream value type, its pinned upstream source,
//!   the Land DTO contract path and family/key, whether a Rust wire converter
//!   is generated, the field rows and the DTO defaults for fields the upstream
//!   value does not carry.
//! - `Defaults`: `(DTO field, Rust default expression)` pairs; the generator
//!   refuses a DTO field that is neither mapped nor defaulted.
//!
//! ## Limits
//!
//! - `DTO_Family` and `DTO_Key` are empty only for a DTO-less wire family
//!   (`Selection`), whose target is the vanilla selection wire object.

/// One value-type converter family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConverterRowRow {
	/// The family name and generated function prefix.
	pub Family: &'static str,

	/// The upstream TypeScript class or interface name.
	pub Upstream: &'static str,

	/// The pinned upstream source file, repository-relative.
	pub Source: &'static str,

	/// The Rust DTO type path.
	pub DTO_Type: &'static str,

	/// The Common DTO family name.
	pub DTO_Family: &'static str,

	/// The DTO item key relative to the family root.
	pub DTO_Key: &'static str,

	/// Whether the Rust wire converter is generated.
	pub Rust: bool,

	/// The converted fields.
	pub Fields: &'static [Field::ConverterFieldRow],

	/// DTO fields the upstream value does not carry: the DTO field name, its
	/// wire key and the Rust default expression.
	pub Defaults: &'static [(&'static str, &'static str, &'static str)],
}

use super::Field;
