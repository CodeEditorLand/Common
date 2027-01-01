//! # FileSystem::DTO::Type::Bits::Record: a checked file-type bitmask

/// A checked file-type bitmask, serialised as its numeric value.
#[derive(
	Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default,
)]
#[serde(transparent)]
pub struct BitsRecordRow {
	/// The raw bitmask, exactly as it crosses the wire.
	pub Value: u8,
}

/// Construction: `New`.
pub mod Build;

/// Bit and state reads.
pub mod Read;

/// `From` conversions.
pub mod Impl;

use serde::{Deserialize, Serialize};
