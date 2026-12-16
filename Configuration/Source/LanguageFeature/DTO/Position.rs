//! # PositionDTO
//!
//! Defines the Data Transfer Object for representing a zero-based line and
//! column position in a text document.
//!
//! Exports: `Struct`.

use serde::{Deserialize, Serialize};

/// The checked UTF-16/UTF-8 column conversion.
pub mod Coordinate;

/// A serializable struct representing a position in a text document,

/// consisting of a line number and a column number. This is a fundamental
/// building block for many other DTOs.
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// The zero-based line number.
	pub LineNumber:u32,

	/// The zero-based column number.
	pub Column:u32,
}
