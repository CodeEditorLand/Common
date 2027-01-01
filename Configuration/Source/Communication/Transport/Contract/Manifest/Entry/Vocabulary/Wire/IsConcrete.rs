//! # Transport::Manifest::Entry::Vocabulary::Wire::IsConcrete: whether a concrete carrier is named

impl super::VocabularyWire {

	/// Whether a concrete carrier is named (not `None`).
	pub fn IsConcrete(&self) -> bool { !matches!(self, Self::None) }
}
