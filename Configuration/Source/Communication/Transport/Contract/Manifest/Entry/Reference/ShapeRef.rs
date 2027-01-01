//! # Transport::Manifest::Entry::Reference::ShapeRef: a reference to the payload shape of a manifest row

/// A reference to the payload shape of a manifest row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReferenceShapeRef {
	/// The shape name (e.g. a method or message name).
	pub Name: String,

	/// The owning schema id, or empty when the source carries no schema id.
	#[serde(rename = "SchemaID")]
	pub SchemaID: String,

	/// Which owner the shape comes from.
	pub Source: ShapeSource::VocabularyShapeSource,
}

/// The empty shape: `Source = None`, empty name and schema id.
mod None;

/// A named shape owned by `Source`.
mod New;

/// `Default` is the empty shape.
mod ImplDefault;

/// Validate the shape reference.
mod Validate;

use serde::{Deserialize, Serialize};

use super::super::Vocabulary::ShapeSource;
