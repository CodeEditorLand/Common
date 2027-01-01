//! # Transport::Manifest::Entry::Reference::ShapeRef::None: the empty shape

impl super::ReferenceShapeRef {

	/// The empty shape: `Source = None`, empty name and schema id.
	pub fn None() -> Self {
		Self {
			Name:String::new(),

			SchemaID:String::new(),

			Source:super::super::super::Vocabulary::ShapeSource::VocabularyShapeSource::None,
		}
	}
}
