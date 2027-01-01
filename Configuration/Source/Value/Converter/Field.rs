//! # Common::Value::Converter::Field: one converted field row
//!
//! ## Contract
//!
//! - `ConverterFieldRow`: names the upstream dotted path, the extHost wire
//!   path, the DTO field, the value kind and the upstream/wire transforms.
//! - `MUST` keep the upstream path relative to the upstream value object; a dot
//!   traverses a nested object (for example `range.start.line`).
//! - `MUST` keep the wire path relative to the extHost wire object; a dot
//!   traverses a nested object (for example `range`).
//!
//! ## Limits
//!
//! - A path segment is matched against the exact key and, for upstream
//!   TypeScript private fields, the `_`-prefixed key (`line` also reads
//!   `_line`).

/// One field conversion row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConverterFieldRow {
	/// The upstream VS Code dotted path.
	pub Upstream: &'static str,

	/// The extHost wire dotted path (the generated Rust converter reads it).
	pub Wire: &'static str,

	/// The DTO field name (the DTO wire key for a DTO-less wire family).
	pub DTO: &'static str,

	/// The DTO value kind.
	pub Kind: Kind::ConverterKindEnum,

	/// The transform from the upstream value to the DTO.
	pub Transform: Transform::ConverterTransform,

	/// The transform from the extHost wire value to the DTO.
	pub Wire_Transform: Transform::ConverterTransform,
}

use super::{Kind, Transform};
