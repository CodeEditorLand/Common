//! # FileSystem::DTO::Type::Bits::Record::Read::Contains: whether every bit of Flag is set

impl super::super::BitsRecordRow {

	/// Whether every bit of `Flag` is set.
	///
	/// `Unknown` is not a flag: it matches only the value `0`. A generic
	/// subset test would report every value as containing zero, which would
	/// make the one value that means "no type" appear everywhere.
	pub fn Contains(&self, Flag:u8) -> bool {
		match Flag {
			Unknown => self.Value == Unknown,

			_ => self.Value & Flag == Flag,
		}
	}
}

use crate::FileSystem::DTO::Type::Bits::Unknown::Const as Unknown;
