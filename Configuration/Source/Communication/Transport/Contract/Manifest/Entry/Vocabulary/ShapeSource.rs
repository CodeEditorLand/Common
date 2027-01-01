//! # Transport::Manifest::Entry::Vocabulary::ShapeSource: where a shape reference is owned

/// Where a shape reference is owned.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum VocabularyShapeSource {

	/// A Rest schema fact.
	Rest,

	/// A derived ExtHostRPC protocol shape.
	Protocol,

	/// A Common DTO or contract type.
	Common,

	/// A Vine protocol message.
	Proto,

	/// No shape is attached to the row.
	None,
}

use serde::{Deserialize, Serialize};
