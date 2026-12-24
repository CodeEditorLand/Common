//! # FileSystem::DTO::Type::Bits::Record: a checked file-type bitmask

use serde::{Deserialize, Serialize};

/// A checked file-type bitmask, serialised as its numeric value.
#[derive(
	Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash, Default,
)]
#[serde(transparent)]
pub struct Struct {
	/// The raw bitmask, exactly as it crosses the wire.
	pub Value:u8,
}

/// Construction: `New`.
pub mod Build;

/// Bit and state reads.
pub mod Read;

/// `From` conversions.
pub mod Impl;
