//! # Transport::Manifest::Entry::Reference::ShapeRef::None: the empty shape

impl super::Struct {

	/// The empty shape: `Source = None`, empty name and schema id.
	pub fn None() -> Self {
		Self {
			Name:String::new(),

			SchemaID:String::new(),

			Source:super::super::super::Vocabulary::ShapeSource::Enum::None,
		}
	}
}
