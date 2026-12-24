//! # Transport::Manifest::Entry::Reference::ShapeRef::Validate: validate the shape reference

impl super::Struct {
	/// Validate the shape reference: `Source = None` carries no name or schema
	/// id; any other source names the shape and, when present, its schema id.
	pub fn Validate(&self) -> Result<(), String> {
		if self.Source == ShapeSource::None {
			if !self.Name.is_empty() || !self.SchemaId.is_empty() {
				return Err(
					"shape with Source=None must have an empty Name and SchemaId"
						.to_string(),
				);
			}

			return Ok(());
		}

		CheckIdentifier::Fn("shape name", &self.Name)?;

		if !self.SchemaId.is_empty() {
			CheckIdentifier::Fn("shape schema id", &self.SchemaId)?;
		}

		Ok(())
	}
}

use crate::Transport::Manifest::Validate::CheckIdentifier;
use super::super::super::Vocabulary::ShapeSource::Enum as ShapeSource;
