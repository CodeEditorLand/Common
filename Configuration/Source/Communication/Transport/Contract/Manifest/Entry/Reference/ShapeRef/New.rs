//! # Transport::Manifest::Entry::Reference::ShapeRef::New: a named shape owned by a source

impl super::ReferenceShapeRef {
	/// A named shape owned by `Source`.
	pub fn New(
		Name: impl Into<String>,

		SchemaID: impl Into<String>,

		Source: ShapeSource,
	) -> Self {
		Self { Name: Name.into(), SchemaID: SchemaID.into(), Source }
	}
}

use super::super::super::Vocabulary::ShapeSource::VocabularyShapeSource as ShapeSource;
