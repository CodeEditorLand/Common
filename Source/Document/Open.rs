//! # Document::Open: open or create a document
//!
//! ## What this is
//!
//! An `Action::Struct` that, when executed, opens an existing document from a URI
//! or creates a new untitled document, optionally with initial content.
//!
//! ## Why it exists
//!
//! Opening is a host operation: it touches file I/O and the central document
//! store. The effect names the request and returns the canonical `Url` every
//! later call will use.
//!
//! ## What it refuses
//!
//! - A second identity: the returned `Url` is the document's only key.
//!
//! Exports: `Fn`.

use std::sync::Arc;

use serde_json::Value;
use url::Url;

use super::Provider;
use crate::{
	Effect::Action,
	Error::Common,
};

/// Creates an effect that, when executed, will open an existing document from a
/// URI or create a new untitled document, potentially with initial content.
///
/// # Parameters
///
/// * `URIComponentsDTO`: A `serde_json::Value` DTO representing the URI of the
///   document to open, or `null` for a new untitled document.
/// * `LanguageIdentifier`: An optional language ID, primarily for new untitled
///   documents.
/// * `Content`: Optional initial content for a new untitled document.
///
/// # Returns
///
/// An `Action::Struct` that resolves with the canonical `Url` of the opened
/// document.
pub fn Fn(
	URIComponentsDTO:Value,

	LanguageIdentifier:Option<String>,

	Content:Option<String>,
) -> Action::Struct<Arc<dyn Provider::Trait>, Common::Enum, Url> {
	Action::Struct::New(Arc::new(move |Capability:Arc<dyn Provider::Trait>| {
		let URIDTOClone = URIComponentsDTO.clone();

		let LanguageIdentifierClone = LanguageIdentifier.clone();

		let ContentClone = Content.clone();

		Box::pin(async move {
			Capability
				.OpenDocument(
					URIDTOClone,
					LanguageIdentifierClone,
					ContentClone,
				)
				.await
		})
	}))
}
