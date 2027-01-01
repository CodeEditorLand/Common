//! # FileSystem::DTO::Type::FromRaw: the named variant for a raw value, when one exists

impl super::ContractDTOEnum {
	/// The named variant for a raw value, when one exists.
	///
	/// A combined value (`65`, `66`) has no named variant; the caller reads it
	/// through `Bits` instead.
	pub fn FromRaw(Value: u8) -> Option<Self> {
		match Value {
			0 => Some(Self::Unknown),

			1 => Some(Self::File),

			2 => Some(Self::Directory),

			64 => Some(Self::SymbolicLink),

			_ => None,
		}
	}
}
